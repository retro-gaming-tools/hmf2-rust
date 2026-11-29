#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_1113b25d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b25d); }
 let mut pc: u32 = 0x1113b25d;
 loop { match pc {
 0x1113b25d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x1113b278; continue; }
  pc = 0x1113b26a; continue;
 }
 0x1113b26a => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b272); f_1113a34d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113b390; continue;
 }
 0x1113b278 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1113b28d; continue; }
  pc = 0x1113b27f; continue;
 }
 0x1113b27f => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113b285); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113b286; continue;
 }
 0x1113b286 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113b390; continue;
 }
 0x1113b28d => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113b371; continue; }
  pc = 0x1113b298; continue;
 }
 0x1113b298 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1113b29f); f_1113ea39(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113b2a5); f_1113eaed(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113b346; continue; }
  pc = 0x1113b2b2; continue;
 }
 0x1113b2b2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1118c08cu32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113b2fc; continue; }
  pc = 0x1113b2ba; continue;
 }
 0x1113b2ba => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113b2c2); f_1113f2f8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113b2cd; continue; }
  pc = 0x1113b2c9; continue;
 }
 0x1113b2c9 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x1113b2f8; continue;
 }
 0x1113b2cd => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113b2d3); f_1113ee43(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1113b2fc; continue; }
  pc = 0x1113b2da; continue;
 }
 0x1113b2da => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x1113b2e4; continue; }
  pc = 0x1113b2e2; continue;
 }
 0x1113b2e2 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1113b2e4; continue;
 }
 0x1113b2e4 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113b2ec); f_11140870(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b2f5); f_1113eb18(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x1113b2f8; continue;
 }
 0x1113b2f8 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1113b33c; continue; }
  pc = 0x1113b2fc; continue;
 }
 0x1113b2fc => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1113b303; continue; }
  pc = 0x1113b300; continue;
 }
 0x1113b300 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113b303; continue;
 }
 0x1113b303 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.r32(0x11153004u32); cpu.push(0x1113b318); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1113b33c; continue; }
  pc = 0x1113b31e; continue;
 }
 0x1113b31e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x1113b328; continue; }
  pc = 0x1113b326; continue;
 }
 0x1113b326 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1113b328; continue;
 }
 0x1113b328 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113b330); f_11140870(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b339); f_1113eb18(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x1113b33c; continue;
 }
 0x1113b33c => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1113b343); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113b36d; continue;
 }
 0x1113b346 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1113b34d); f_1113ea9a(cpu);
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113b355; continue; }
  pc = 0x1113b352; continue;
 }
 0x1113b352 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113b355; continue;
 }
 0x1113b355 => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.r32(0x1115302cu32); cpu.push(0x1113b36b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1113b36d; continue;
 }
 0x1113b36d => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1113b38e; continue; }
  pc = 0x1113b371; continue;
 }
 0x1113b371 => {
  { cpu.sub32(cpu.r32(0x112cdd94u32), 0x0u32); }
  if cpu.zf { pc = 0x1113b38e; continue; }
  pc = 0x1113b37a; continue;
 }
 0x1113b37a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113b380); f_1113e8d8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113b28d; continue; }
  pc = 0x1113b389; continue;
 }
 0x1113b389 => {
  pc = 0x1113b286; continue;
 }
 0x1113b38e => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1113b390; continue;
 }
 0x1113b390 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b395(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b395); }
 let mut pc: u32 = 0x1113b395;
 loop { match pc {
 0x1113b395 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1113b39d); f_1113ea39(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113b3a7); f_1113eaed(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113b3bd; continue; }
  pc = 0x1113b3ad; continue;
 }
 0x1113b3ad => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.sub32(cpu.esi, 0x9u32); cpu.esi = v; }
  cpu.push(0x1113b3ba); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113b3d6; continue;
 }
 0x1113b3bd => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1113b3c4); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.r32(0x11153030u32); cpu.push(0x1113b3d4); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1113b3d6; continue;
 }
 0x1113b3d6 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b3da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b3da); }
 let mut pc: u32 = 0x1113b3da;
 loop { match pc {
 0x1113b3da => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x19930520u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edi); }
  if cpu.zf { pc = 0x1113b3f0; continue; }
  pc = 0x1113b3eb; continue;
 }
 0x1113b3eb => {
  cpu.push(0x1113b3f0); f_1113be39(cpu);
  pc = 0x1113b3f0; continue;
 }
 0x1113b3f0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x66u8); }
  if cpu.zf { pc = 0x1113b418; continue; }
  pc = 0x1113b3f9; continue;
 }
 0x1113b3f9 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1113b46e; continue; }
  pc = 0x1113b3ff; continue;
 }
 0x1113b3ff => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1113b46e; continue; }
  pc = 0x1113b405; continue;
 }
 0x1113b405 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b413); f_1113b72f(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x1113b46e; continue;
 }
 0x1113b418 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), 0x0u32); }
  if cpu.zf { pc = 0x1113b46e; continue; }
  pc = 0x1113b41e; continue;
 }
 0x1113b41e => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x1113b452; continue; }
  pc = 0x1113b426; continue;
 }
 0x1113b426 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x1113b452; continue; }
  pc = 0x1113b42b; continue;
 }
 0x1113b42b => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1113b452; continue; }
  pc = 0x1113b435; continue;
 }
 0x1113b435 => {
  { let v: u32 = cpu.r8(0x24u32.wrapping_add(cpu.ebp)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.ecx; cpu.push(0x1113b44d); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x1113b471; continue;
 }
 0x1113b452 => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113b46b); f_1113b475(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x1113b46e; continue;
 }
 0x1113b46e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1113b471; continue;
 }
 0x1113b471 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b475(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b475); }
 let mut pc: u32 = 0x1113b475;
 loop { match pc {
 0x1113b475 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffecu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x1113b495; continue; }
  pc = 0x1113b48d; continue;
 }
 0x1113b48d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf != cpu.of) { pc = 0x1113b49a; continue; }
  pc = 0x1113b495; continue;
 }
 0x1113b495 => {
  cpu.push(0x1113b49a); f_1113be39(cpu);
  pc = 0x1113b49a; continue;
 }
 0x1113b49a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xe06d7363u32; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x19930520u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x1113b5fd; continue; }
  pc = 0x1113b4b2; continue;
 }
 0x1113b4b2 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x1113b51a; continue; }
  pc = 0x1113b4b8; continue;
 }
 0x1113b4b8 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x1113b51a; continue; }
  pc = 0x1113b4bd; continue;
 }
 0x1113b4bd => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1113b51a; continue; }
  pc = 0x1113b4c3; continue;
 }
 0x1113b4c3 => {
  cpu.push(0x1113b4c8); f_1113bcd1(cpu);
  { cpu.sub32(cpu.r32(0x6cu32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1113b5f8; continue; }
  pc = 0x1113b4d2; continue;
 }
 0x1113b4d2 => {
  cpu.push(0x1113b4d7); f_1113bcd1(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  cpu.push(0x1113b4df); f_1113bcd1(cpu);
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113b4f1); f_11140ba5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113b4fc; continue; }
  pc = 0x1113b4f7; continue;
 }
 0x1113b4f7 => {
  cpu.push(0x1113b4fc); f_1113be39(cpu);
  pc = 0x1113b4fc; continue;
 }
 0x1113b4fc => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x1113b5fd; continue; }
  pc = 0x1113b504; continue;
 }
 0x1113b504 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x1113b51a; continue; }
  pc = 0x1113b50a; continue;
 }
 0x1113b50a => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x1113b51a; continue; }
  pc = 0x1113b50f; continue;
 }
 0x1113b50f => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1113b51a; continue; }
  pc = 0x1113b515; continue;
 }
 0x1113b515 => {
  cpu.push(0x1113b51a); f_1113be39(cpu);
  pc = 0x1113b51a; continue;
 }
 0x1113b51a => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); }
  if !cpu.zf { pc = 0x1113b5fd; continue; }
  pc = 0x1113b522; continue;
 }
 0x1113b522 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x3u32); }
  if !cpu.zf { pc = 0x1113b5fd; continue; }
  pc = 0x1113b52c; continue;
 }
 0x1113b52c => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), cpu.edi); }
  if !cpu.zf { pc = 0x1113b5fd; continue; }
  pc = 0x1113b535; continue;
 }
 0x1113b535 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b54c); f_11139b45(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1113b551; continue;
 }
 0x1113b551 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x1113b5e8; continue; }
  pc = 0x1113b55d; continue;
 }
 0x1113b55d => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113b5dd; continue; }
  pc = 0x1113b561; continue;
 }
 0x1113b561 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113b5dd; continue; }
  pc = 0x1113b566; continue;
 }
 0x1113b566 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113b5da; continue; }
  pc = 0x1113b576; continue;
 }
 0x1113b576 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113b5a7; continue; }
  pc = 0x1113b588; continue;
 }
 0x1113b588 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b595); f_1113b6d2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113b5b6; continue; }
  pc = 0x1113b59c; continue;
 }
 0x1113b59c => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113b588; continue; }
  pc = 0x1113b5a7; continue;
 }
 0x1113b5a7 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0x10u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113b576; continue; }
  pc = 0x1113b5b4; continue;
 }
 0x1113b5b4 => {
  pc = 0x1113b5da; continue;
 }
 0x1113b5b6 => {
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
  cpu.push(0x1113b5d7); f_1113b7e3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  pc = 0x1113b5da; continue;
 }
 0x1113b5da => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1113b5dd; continue;
 }
 0x1113b5dd => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x1113b551; continue;
 }
 0x1113b5e8 => {
  { cpu.sub8(cpu.r8(0x1cu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x1113b5f8; continue; }
  pc = 0x1113b5ee; continue;
 }
 0x1113b5ee => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113b5f6); f_1113bb67(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113b5f8; continue;
 }
 0x1113b5f8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113b5fd => {
  { cpu.sub8(cpu.r8(0x1cu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113b623; continue; }
  pc = 0x1113b603; continue;
 }
 0x1113b603 => {
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113b61e); f_1113b628(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  pc = 0x1113b5f8; continue;
 }
 0x1113b623 => {
  pc = 0x1113bdd8; continue;
 }
 0x1113bdd8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11158630u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  cpu.push(0x1113be07); f_1113bcd1(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1113be2b; continue; }
  pc = 0x1113be0c; continue;
 }
 0x1113be0c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be18); f_1113bcd1(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1113be1b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113be2b; continue;
 }
 0x1113be2b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be34); f_1113be34(cpu);
  f_1113be34(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b628(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b628); }
 let mut pc: u32 = 0x1113b628;
 loop { match pc {
 0x1113b628 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113b634); f_1113bcd1(cpu);
  { cpu.sub32(cpu.r32(0x68u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1113b65b; continue; }
  pc = 0x1113b63a; continue;
 }
 0x1113b63a => {
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b654); f_11139a1a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113b6ce; continue; }
  pc = 0x1113b65b; continue;
 }
 0x1113b65b => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b672); f_11139b45(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1113b677; continue;
 }
 0x1113b677 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x1113b6ce; continue; }
  pc = 0x1113b67f; continue;
 }
 0x1113b67f => {
  { cpu.sub32(cpu.edi, cpu.r32(0x0u32.wrapping_add(cpu.esi))); }
  if (cpu.sf != cpu.of) { pc = 0x1113b6c6; continue; }
  pc = 0x1113b683; continue;
 }
 0x1113b683 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.esi))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113b6c6; continue; }
  pc = 0x1113b688; continue;
 }
 0x1113b688 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1113b6a0; continue; }
  pc = 0x1113b69a; continue;
 }
 0x1113b69a => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x1113b6c6; continue; }
  pc = 0x1113b6a0; continue;
 }
 0x1113b6a0 => {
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
  cpu.push(0x1113b6c3); f_1113b7e3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  pc = 0x1113b6c6; continue;
 }
 0x1113b6c6 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  pc = 0x1113b677; continue;
 }
 0x1113b6ce => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b6d2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b6d2); }
 let mut pc: u32 = 0x1113b6d2;
 loop { match pc {
 0x1113b6d2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113b729; continue; }
  pc = 0x1113b6df; continue;
 }
 0x1113b6df => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x0u8); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if cpu.zf { pc = 0x1113b729; continue; }
  pc = 0x1113b6e8; continue;
 }
 0x1113b6e8 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1113b703; continue; }
  pc = 0x1113b6f3; continue;
 }
 0x1113b6f3 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1113b6fd); f_1113f5f0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113b725; continue; }
  pc = 0x1113b703; continue;
 }
 0x1113b703 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x2u8); }
  if cpu.zf { pc = 0x1113b70d; continue; }
  pc = 0x1113b708; continue;
 }
 0x1113b708 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x8u8); }
  if cpu.zf { pc = 0x1113b725; continue; }
  pc = 0x1113b70d; continue;
 }
 0x1113b70d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1113b71c; continue; }
  pc = 0x1113b717; continue;
 }
 0x1113b717 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x1u8); }
  if cpu.zf { pc = 0x1113b725; continue; }
  pc = 0x1113b71c; continue;
 }
 0x1113b71c => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x1113b729; continue; }
  pc = 0x1113b720; continue;
 }
 0x1113b720 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x2u8); }
  if !cpu.zf { pc = 0x1113b729; continue; }
  pc = 0x1113b725; continue;
 }
 0x1113b725 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113b72c; continue;
 }
 0x1113b729 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1113b72c; continue;
 }
 0x1113b72c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b72f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b72f); }
 let mut pc: u32 = 0x1113b72f;
 loop { match pc {
 0x1113b72f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111585e8u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  pc = 0x1113b761; continue;
 }
 0x1113b761 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x1113b7bb; continue; }
  pc = 0x1113b766; continue;
 }
 0x1113b766 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113b770; continue; }
  pc = 0x1113b76b; continue;
 }
 0x1113b76b => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x1113b775; continue; }
  pc = 0x1113b770; continue;
 }
 0x1113b770 => {
  cpu.push(0x1113b775); f_1113be39(cpu);
  pc = 0x1113b775; continue;
 }
 0x1113b775 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113b790; continue; }
  pc = 0x1113b784; continue;
 }
 0x1113b784 => {
  { let v = 0x103u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113b790); f_1113bc00(cpu);
  pc = 0x1113b790; continue;
 }
 0x1113b790 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113b7b0; continue;
 }
 0x1113b7b0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113b761; continue;
 }
 0x1113b7bb => {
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
pub fn f_1113b796(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b796); }
 let mut pc: u32 = 0x1113b796;
 loop { match pc {
 0x1113b796 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b79e); f_1113b7cd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b7a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b7a0); }
 let mut pc: u32 = 0x1113b7a0;
 loop { match pc {
 0x1113b761 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x1113b7bb; continue; }
  pc = 0x1113b766; continue;
 }
 0x1113b766 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113b770; continue; }
  pc = 0x1113b76b; continue;
 }
 0x1113b76b => {
  { cpu.sub32(cpu.esi, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x1113b775; continue; }
  pc = 0x1113b770; continue;
 }
 0x1113b770 => {
  cpu.push(0x1113b775); f_1113be39(cpu);
  pc = 0x1113b775; continue;
 }
 0x1113b775 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113b790; continue; }
  pc = 0x1113b784; continue;
 }
 0x1113b784 => {
  { let v = 0x103u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113b790); f_1113bc00(cpu);
  pc = 0x1113b790; continue;
 }
 0x1113b790 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113b7b0; continue;
 }
 0x1113b7a0 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x1113b7b0; continue;
 }
 0x1113b7b0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113b761; continue;
 }
 0x1113b7bb => {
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
pub fn f_1113b7cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b7cd); }
 let mut pc: u32 = 0x1113b7cd;
 loop { match pc {
 0x1113b7cd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if cpu.zf { pc = 0x1113b7de; continue; }
  pc = 0x1113b7db; continue;
 }
 0x1113b7db => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113b7de => {
  pc = 0x1113bdd8; continue;
 }
 0x1113bdd8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11158630u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  cpu.push(0x1113be07); f_1113bcd1(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1113be2b; continue; }
  pc = 0x1113be0c; continue;
 }
 0x1113be0c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be18); f_1113bcd1(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1113be1b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113be2b; continue;
 }
 0x1113be2b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be34); f_1113be34(cpu);
  f_1113be34(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b7e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b7e3); }
 let mut pc: u32 = 0x1113b7e3;
 loop { match pc {
 0x1113b7e3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x1113b805; continue; }
  pc = 0x1113b7f5; continue;
 }
 0x1113b7f5 => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b802); f_1113b9a3(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1113b805; continue;
 }
 0x1113b805 => {
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  if !cpu.zf { pc = 0x1113b811; continue; }
  pc = 0x1113b80e; continue;
 }
 0x1113b80e => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1113b814; continue;
 }
 0x1113b811 => {
  { let v = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x1113b814; continue;
 }
 0x1113b814 => {
  cpu.push(0x1113b819); f_1113991c(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113b82a); f_1113b72f(cpu);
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
  cpu.push(0x1113b84b); f_1113b85e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113b859; continue; }
  pc = 0x1113b852; continue;
 }
 0x1113b852 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113b859); f_111398da(cpu);
  pc = 0x1113b859; continue;
 }
 0x1113b859 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b85e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b85e); }
 let mut pc: u32 = 0x1113b85e;
 loop { match pc {
 0x1113b85e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111585f8u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  cpu.push(0x1113b89c); f_1113bcd1(cpu);
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113b8a7); f_1113bcd1(cpu);
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113b8b2); f_1113bcd1(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x6cu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1113b8bd); f_1113bcd1(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113b8de); f_111399a1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113b8f1); f_1113b92b(cpu);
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
pub fn f_1113b903(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b903); }
 let mut pc: u32 = 0x1113b903;
 loop { match pc {
 0x1113b903 => {
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113b90b); f_1113b979(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b90d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b90d); }
 let mut pc: u32 = 0x1113b90d;
 loop { match pc {
 0x1113b8f4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113b90d => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113b91f); f_11139c02(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113b8f4; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b925(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b925); }
 let mut pc: u32 = 0x1113b925;
 loop { match pc {
 0x1113b925 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  f_1113b92b(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b92b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b92b); }
 let mut pc: u32 = 0x1113b92b;
 loop { match pc {
 0x1113b92b => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1113b936); f_1113bcd1(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6cu32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1113b941); f_1113bcd1(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x70u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x1113b978; continue; }
  pc = 0x1113b94f; continue;
 }
 0x1113b94f => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.edi)), 0x3u32); }
  if !cpu.zf { pc = 0x1113b978; continue; }
  pc = 0x1113b955; continue;
 }
 0x1113b955 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.edi)), 0x19930520u32); }
  if !cpu.zf { pc = 0x1113b978; continue; }
  pc = 0x1113b95e; continue;
 }
 0x1113b95e => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1113b978; continue; }
  pc = 0x1113b964; continue;
 }
 0x1113b964 => {
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113b978; continue; }
  pc = 0x1113b96a; continue;
 }
 0x1113b96a => {
  cpu.push(0x1113b96f); f_11139c6a(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113b976); f_1113bb67(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113b978; continue;
 }
 0x1113b978 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b979(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b979); }
 let mut pc: u32 = 0x1113b979;
 loop { match pc {
 0x1113b979 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x1113b9a0; continue; }
  pc = 0x1113b987; continue;
 }
 0x1113b987 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x1113b9a0; continue; }
  pc = 0x1113b98d; continue;
 }
 0x1113b98d => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x19930520u32); }
  if !cpu.zf { pc = 0x1113b9a0; continue; }
  pc = 0x1113b996; continue;
 }
 0x1113b996 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x1113b9a0; continue; }
  pc = 0x1113b99c; continue;
 }
 0x1113b99c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113b9a0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113b9a3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113b9a3); }
 let mut pc: u32 = 0x1113b9a3;
 loop { match pc {
 0x1113b9a3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11158610u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  if cpu.zf { pc = 0x1113bb4c; continue; }
  pc = 0x1113b9d7; continue;
 }
 0x1113b9d7 => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1113bb4c; continue; }
  pc = 0x1113b9e1; continue;
 }
 0x1113b9e1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb4c; continue; }
  pc = 0x1113b9ec; continue;
 }
 0x1113b9ec => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x8u8); }
  if cpu.zf { pc = 0x1113ba40; continue; }
  pc = 0x1113b9fc; continue;
 }
 0x1113b9fc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1113ba09); f_11140ba5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb43; continue; }
  pc = 0x1113ba13; continue;
 }
 0x1113ba13 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113ba1b); f_11140bc1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb43; continue; }
  pc = 0x1113ba25; continue;
 }
 0x1113ba25 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  pc = 0x1113ba31; continue;
 }
 0x1113ba31 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113ba37); f_1113bbce(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1113bb48; continue;
 }
 0x1113ba40 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x1113ba9a; continue; }
  pc = 0x1113ba48; continue;
 }
 0x1113ba48 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x1113ba55); f_11140ba5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb43; continue; }
  pc = 0x1113ba5f; continue;
 }
 0x1113ba5f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113ba67); f_11140bc1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb43; continue; }
  pc = 0x1113ba71; continue;
 }
 0x1113ba71 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113ba7d); f_11140c00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esi)), 0x4u32); }
  if !cpu.zf { pc = 0x1113bb48; continue; }
  pc = 0x1113ba8a; continue;
 }
 0x1113ba8a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb48; continue; }
  pc = 0x1113ba94; continue;
 }
 0x1113ba94 => {
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x1113ba31; continue;
 }
 0x1113ba9a => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  if !cpu.zf { pc = 0x1113bae2; continue; }
  pc = 0x1113baa8; continue;
 }
 0x1113baa8 => {
  cpu.push(0x1113baad); f_11140ba5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb43; continue; }
  pc = 0x1113bab7; continue;
 }
 0x1113bab7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113babf); f_11140bc1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb43; continue; }
  pc = 0x1113bac5; continue;
 }
 0x1113bac5 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x1113bad4); f_1113bbce(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113badd); f_11140c00(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1113bb48; continue;
 }
 0x1113bae2 => {
  cpu.push(0x1113bae7); f_11140ba5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb43; continue; }
  pc = 0x1113baed; continue;
 }
 0x1113baed => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113baf5); f_11140bc1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb43; continue; }
  pc = 0x1113bafb; continue;
 }
 0x1113bafb => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1113bb03); f_11140bdd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bb43; continue; }
  pc = 0x1113bb08; continue;
 }
 0x1113bb08 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x1113bb29; continue; }
  pc = 0x1113bb0d; continue;
 }
 0x1113bb0d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x1113bb1b); f_1113bbce(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113bb27); f_11139915(cpu);
  pc = 0x1113bb48; continue;
 }
 0x1113bb29 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x1113bb35); f_1113bbce(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113bb41); f_1113990e(cpu);
  pc = 0x1113bb48; continue;
 }
 0x1113bb43 => {
  cpu.push(0x1113bb48); f_1113be39(cpu);
  pc = 0x1113bb48; continue;
 }
 0x1113bb48 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113bb4c; continue;
 }
 0x1113bb4c => {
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
pub fn f_1113bb5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bb5b); }
 let mut pc: u32 = 0x1113bb5b;
 loop { match pc {
 0x1113bb5b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bb5f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bb5f); }
 let mut pc: u32 = 0x1113bb5f;
 loop { match pc {
 0x1113bb5f => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  pc = 0x1113bdd8; continue;
 }
 0x1113bdd8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11158630u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  cpu.push(0x1113be07); f_1113bcd1(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1113be2b; continue; }
  pc = 0x1113be0c; continue;
 }
 0x1113be0c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be18); f_1113bcd1(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1113be1b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113be2b; continue;
 }
 0x1113be2b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be34); f_1113be34(cpu);
  f_1113be34(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bb67(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bb67); }
 let mut pc: u32 = 0x1113bb67;
 loop { match pc {
 0x1113bb67 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11158620u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  if cpu.zf { pc = 0x1113bbae; continue; }
  pc = 0x1113bb93; continue;
 }
 0x1113bb93 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1113bbae; continue; }
  pc = 0x1113bb9d; continue;
 }
 0x1113bb9d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x1113bbaa); f_1113990e(cpu);
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113bbae; continue;
 }
 0x1113bbae => {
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
pub fn f_1113bbbd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bbbd); }
 let mut pc: u32 = 0x1113bbbd;
 loop { match pc {
 0x1113bbbd => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), (cpu.eax as u8)); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bbc6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bbc6); }
 let mut pc: u32 = 0x1113bbc6;
 loop { match pc {
 0x1113bbc6 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  pc = 0x1113bdd8; continue;
 }
 0x1113bdd8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11158630u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  cpu.push(0x1113be07); f_1113bcd1(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1113be2b; continue; }
  pc = 0x1113be0c; continue;
 }
 0x1113be0c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be18); f_1113bcd1(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1113be1b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113be2b; continue;
 }
 0x1113be2b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be34); f_1113be34(cpu);
  f_1113be34(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bbce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bbce); }
 let mut pc: u32 = 0x1113bbce;
 loop { match pc {
 0x1113bbce => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x1113bbef; continue; }
  pc = 0x1113bbe2; continue;
 }
 0x1113bbe2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  pc = 0x1113bbef; continue;
 }
 0x1113bbef => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bc00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bc00); }
 let mut pc: u32 = 0x1113bc00;
 loop { match pc {
 0x1113bc00 => {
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
  cpu.push(0x1113bc23); f_11139c8d(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x1113bc27); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if !cpu.zf { pc = 0x1113bc3f; continue; }
  pc = 0x1113bc3a; continue;
 }
 0x1113bc3a => {
  { let v: u32 = 0x2u32; cpu.ecx = v; }
  pc = 0x1113bc3f; continue;
 }
 0x1113bc3f => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1113bc45); f_11139c8d(cpu);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bc4c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bc4c); }
 let mut pc: u32 = 0x1113bc4c;
 loop { match pc {
 0x1113bc4c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113bc52); f_1113e9a4(cpu);
  let t = cpu.r32(0x1115303cu32); cpu.push(0x1113bc58); cpu.call(t);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0x1118b9d0u32, v); }
  if cpu.zf { pc = 0x1113bc9c; continue; }
  pc = 0x1113bc62; continue;
 }
 0x1113bc62 => {
  { let v = 0x74u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1113bc6b); f_11140f35(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113bc9c; continue; }
  pc = 0x1113bc73; continue;
 }
 0x1113bc73 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x1118b9d0u32); cpu.push(v); }
  let t = cpu.r32(0x11153038u32); cpu.push(0x1113bc80); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bc9c; continue; }
  pc = 0x1113bc84; continue;
 }
 0x1113bc84 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113bc8a); f_1113bcbe(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  let t = cpu.r32(0x11153034u32); cpu.push(0x1113bc91); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113bc9c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bca0); }
 let mut pc: u32 = 0x1113bca0;
 loop { match pc {
 0x1113bca0 => {
  cpu.push(0x1113bca5); f_1113e9cd(cpu);
  { let v: u32 = cpu.r32(0x1118b9d0u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1113bcbd; continue; }
  pc = 0x1113bcaf; continue;
 }
 0x1113bcaf => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153040u32); cpu.push(0x1113bcb6); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x1118b9d0u32), 0xffffffffu32); cpu.w32(0x1118b9d0u32, v); }
  pc = 0x1113bcbd; continue;
 }
 0x1113bcbd => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bcbe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bcbe); }
 let mut pc: u32 = 0x1113bcbe;
 loop { match pc {
 0x1113bcbe => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1118c2f0u32; cpu.w32(0x50u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bcd1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bcd1); }
 let mut pc: u32 = 0x1113bcd1;
 loop { match pc {
 0x1113bcd1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x1115304cu32); cpu.push(0x1113bcd9); cpu.call(t);
  { let v = cpu.r32(0x1118b9d0u32); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  let t = cpu.r32(0x11153048u32); cpu.push(0x1113bce7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1113bd2c; continue; }
  pc = 0x1113bced; continue;
 }
 0x1113bced => {
  { let v = 0x74u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1113bcf6); f_11140f35(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113bd24; continue; }
  pc = 0x1113bcfe; continue;
 }
 0x1113bcfe => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x1118b9d0u32); cpu.push(v); }
  let t = cpu.r32(0x11153038u32); cpu.push(0x1113bd0b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bd24; continue; }
  pc = 0x1113bd0f; continue;
 }
 0x1113bd0f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113bd15); f_1113bcbe(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  let t = cpu.r32(0x11153034u32); cpu.push(0x1113bd1c); cpu.call(t);
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0xffffffffu32); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113bd2c; continue;
 }
 0x1113bd24 => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x1113bd2b); f_1113b10c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113bd2c; continue;
 }
 0x1113bd2c => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x11153044u32); cpu.push(0x1113bd33); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bd38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bd38); }
 let mut pc: u32 = 0x1113bd38;
 loop { match pc {
 0x1113bd38 => {
  { let v: u32 = cpu.r32(0x1118b9d0u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1113bdd7; continue; }
  pc = 0x1113bd46; continue;
 }
 0x1113bd46 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1113bd5c; continue; }
  pc = 0x1113bd4f; continue;
 }
 0x1113bd4f => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153048u32); cpu.push(0x1113bd56); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1113bdc8; continue; }
  pc = 0x1113bd5c; continue;
 }
 0x1113bd5c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bd6a; continue; }
  pc = 0x1113bd63; continue;
 }
 0x1113bd63 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113bd69); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113bd6a; continue;
 }
 0x1113bd6a => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bd78; continue; }
  pc = 0x1113bd71; continue;
 }
 0x1113bd71 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113bd77); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113bd78; continue;
 }
 0x1113bd78 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bd86; continue; }
  pc = 0x1113bd7f; continue;
 }
 0x1113bd7f => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113bd85); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113bd86; continue;
 }
 0x1113bd86 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bd94; continue; }
  pc = 0x1113bd8d; continue;
 }
 0x1113bd8d => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113bd93); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113bd94; continue;
 }
 0x1113bd94 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bda2; continue; }
  pc = 0x1113bd9b; continue;
 }
 0x1113bd9b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113bda1); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113bda2; continue;
 }
 0x1113bda2 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113bdb0; continue; }
  pc = 0x1113bda9; continue;
 }
 0x1113bda9 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113bdaf); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113bdb0; continue;
 }
 0x1113bdb0 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1118c2f0u32); }
  if cpu.zf { pc = 0x1113bdc1; continue; }
  pc = 0x1113bdba; continue;
 }
 0x1113bdba => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113bdc0); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113bdc1; continue;
 }
 0x1113bdc1 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113bdc7); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113bdc8; continue;
 }
 0x1113bdc8 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x1118b9d0u32); cpu.push(v); }
  let t = cpu.r32(0x11153038u32); cpu.push(0x1113bdd6); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113bdd7; continue;
 }
 0x1113bdd7 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113be20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113be20); }
 let mut pc: u32 = 0x1113be20;
 loop { match pc {
 0x1113be20 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113be24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113be24); }
 let mut pc: u32 = 0x1113be24;
 loop { match pc {
 0x1113be24 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be34); f_1113be34(cpu);
  f_1113be34(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113be34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113be34); }
 let mut pc: u32 = 0x1113be34;
 loop { match pc {
 0x1113be34 => {
  pc = 0x11140fc2; continue;
 }
 0x11140fc2 => {
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x11140fc9); f_11140713(cpu);
  { let v = 0x16u32; cpu.push(v); }
  cpu.push(0x11140fd0); f_111440ca(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x11140fd9); f_1113b16c(cpu);
  f_11140fd9(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113be39(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113be39); }
 let mut pc: u32 = 0x1113be39;
 loop { match pc {
 0x1113be39 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11158648u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  { let v: u32 = cpu.r32(0x1118b9d4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113be81; continue; }
  pc = 0x1113be6b; continue;
 }
 0x1113be6b => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  let t = cpu.eax; cpu.push(0x1113be74); cpu.call(t);
  pc = 0x1113be7d; continue;
 }
 0x1113be7d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113be81; continue;
 }
 0x1113be81 => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be8a); f_1113be8a(cpu);
  f_1113be8a(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113be76(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113be76); }
 let mut pc: u32 = 0x1113be76;
 loop { match pc {
 0x1113be76 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113be7a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113be7a); }
 let mut pc: u32 = 0x1113be7a;
 loop { match pc {
 0x1113be7a => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be8a); f_1113be8a(cpu);
  f_1113be8a(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113be8a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113be8a); }
 let mut pc: u32 = 0x1113be8a;
 loop { match pc {
 0x1113bdd8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11158630u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  cpu.push(0x1113be07); f_1113bcd1(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1113be2b; continue; }
  pc = 0x1113be0c; continue;
 }
 0x1113be0c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be18); f_1113bcd1(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1113be1b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113be2b; continue;
 }
 0x1113be2b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be34); f_1113be34(cpu);
  f_1113be34(cpu); return;
 }
 0x1113be8a => {
  pc = 0x1113bdd8; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113be8f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113be8f); }
 let mut pc: u32 = 0x1113be8f;
 loop { match pc {
 0x1113be8f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.and8((cpu.eax as u8), 0x82u8); }
  if cpu.zf { pc = 0x1113bf9b; continue; }
  pc = 0x1113bea5; continue;
 }
 0x1113bea5 => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1113bf9b; continue; }
  pc = 0x1113bead; continue;
 }
 0x1113bead => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1113bec7; continue; }
  pc = 0x1113beb1; continue;
 }
 0x1113beb1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x1113bf9b; continue; }
  pc = 0x1113bebd; continue;
 }
 0x1113bebd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfeu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1113bec7; continue;
 }
 0x1113bec7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8) & 0xefu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and16((cpu.eax as u16), 0x10cu16); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1113bf01; continue; }
  pc = 0x1113bedf; continue;
 }
 0x1113bedf => {
  { cpu.sub32(cpu.esi, 0x1118bd68u32); }
  if cpu.zf { pc = 0x1113beef; continue; }
  pc = 0x1113bee7; continue;
 }
 0x1113bee7 => {
  { cpu.sub32(cpu.esi, 0x1118bd88u32); }
  if !cpu.zf { pc = 0x1113befa; continue; }
  pc = 0x1113beef; continue;
 }
 0x1113beef => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113bef5); f_111412e5(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113bf01; continue; }
  pc = 0x1113befa; continue;
 }
 0x1113befa => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113bf00); f_111412a1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113bf01; continue;
 }
 0x1113bf01 => {
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x108u16); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x1113bf71; continue; }
  pc = 0x1113bf0a; continue;
 }
 0x1113bf0a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113bf31; continue; }
  pc = 0x1113bf21; continue;
 }
 0x1113bf21 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113bf29); f_111410b1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113bf67; continue;
 }
 0x1113bf31 => {
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x1113bf4f; continue; }
  pc = 0x1113bf36; continue;
 }
 0x1113bf36 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  pc = 0x1113bf54; continue;
 }
 0x1113bf4f => {
  { let v: u32 = 0x1118c230u32; cpu.eax = v; }
  pc = 0x1113bf54; continue;
 }
 0x1113bf54 => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x20u8); }
  if cpu.zf { pc = 0x1113bf67; continue; }
  pc = 0x1113bf5a; continue;
 }
 0x1113bf5a => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113bf64); f_11140fd9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1113bf67; continue;
 }
 0x1113bf67 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113bf85; continue;
 }
 0x1113bf71 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113bf7f); f_111410b1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113bf85; continue;
 }
 0x1113bf85 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  if cpu.zf { pc = 0x1113bf91; continue; }
  pc = 0x1113bf8b; continue;
 }
 0x1113bf8b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1113bfa0; continue;
 }
 0x1113bf91 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x1113bfa3; continue;
 }
 0x1113bf9b => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1113bfa0; continue;
 }
 0x1113bfa0 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1113bfa3; continue;
 }
 0x1113bfa3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113bfa7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113bfa7); }
 let mut pc: u32 = 0x1113bfa7;
 loop { match pc {
 0x1113bfa7 => {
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
  if cpu.zf { pc = 0x1113c6c0; continue; }
  pc = 0x1113bfcc; continue;
 }
 0x1113bfcc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1113bfdb; continue;
 }
 0x1113bfd3 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1113bfdb; continue;
 }
 0x1113bfdb => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x1113c6c0; continue; }
  pc = 0x1113bfe4; continue;
 }
 0x1113bfe4 => {
  { cpu.sub8((cpu.ebx as u8), 0x20u8); }
  if (cpu.sf != cpu.of) { pc = 0x1113bffc; continue; }
  pc = 0x1113bfe9; continue;
 }
 0x1113bfe9 => {
  { cpu.sub8((cpu.ebx as u8), 0x78u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113bffc; continue; }
  pc = 0x1113bfee; continue;
 }
 0x1113bfee => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x11158640u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  pc = 0x1113bffe; continue;
 }
 0x1113bffc => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1113bffe; continue;
 }
 0x1113bffe => {
  { let v: u32 = cpu.r8(0x11158660u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(8))) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7u32); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113c6af; continue; }
  pc = 0x1113c015; continue;
 }
 0x1113c015 => {
  pc = cpu.r32(0x1113c6c8u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1113c01c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c037 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x20u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c07a; continue; }
  pc = 0x1113c03f; continue;
 }
 0x1113c03f => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c071; continue; }
  pc = 0x1113c044; continue;
 }
 0x1113c044 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x8u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c068; continue; }
  pc = 0x1113c049; continue;
 }
 0x1113c049 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c05f; continue; }
  pc = 0x1113c04d; continue;
 }
 0x1113c04d => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1113c6af; continue; }
  pc = 0x1113c056; continue;
 }
 0x1113c056 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x8u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c05f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x4u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c068 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c071 => {
  { let v: u8 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c07a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x2u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c083 => {
  { cpu.sub8((cpu.ebx as u8), 0x2au8); }
  if !cpu.zf { pc = 0x1113c0ab; continue; }
  pc = 0x1113c088; continue;
 }
 0x1113c088 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c091); f_1113c786(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x1113c6af; continue; }
  pc = 0x1113c09d; continue;
 }
 0x1113c09d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x4u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x1113c0a3; continue;
 }
 0x1113c0a3 => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c0ab => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  pc = 0x1113c0a3; continue;
 }
 0x1113c0ba => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c0c2 => {
  { cpu.sub8((cpu.ebx as u8), 0x2au8); }
  if !cpu.zf { pc = 0x1113c0e5; continue; }
  pc = 0x1113c0c7; continue;
 }
 0x1113c0c7 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c0d0); f_1113c786(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x1113c6af; continue; }
  pc = 0x1113c0dc; continue;
 }
 0x1113c0dc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c0e5 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c0f7 => {
  { cpu.sub8((cpu.ebx as u8), 0x49u8); }
  if cpu.zf { pc = 0x1113c12a; continue; }
  pc = 0x1113c0fc; continue;
 }
 0x1113c0fc => {
  { cpu.sub8((cpu.ebx as u8), 0x68u8); }
  if cpu.zf { pc = 0x1113c121; continue; }
  pc = 0x1113c101; continue;
 }
 0x1113c101 => {
  { cpu.sub8((cpu.ebx as u8), 0x6cu8); }
  if cpu.zf { pc = 0x1113c118; continue; }
  pc = 0x1113c106; continue;
 }
 0x1113c106 => {
  { cpu.sub8((cpu.ebx as u8), 0x77u8); }
  if !cpu.zf { pc = 0x1113c6af; continue; }
  pc = 0x1113c10f; continue;
 }
 0x1113c10f => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c118 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x10u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c121 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x20u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c12a => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x36u8); }
  if !cpu.zf { pc = 0x1113c143; continue; }
  pc = 0x1113c12f; continue;
 }
 0x1113c12f => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.edi)), 0x34u8); }
  if !cpu.zf { pc = 0x1113c143; continue; }
  pc = 0x1113c135; continue;
 }
 0x1113c135 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c143 => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c146; continue;
 }
 0x1113c146 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x1113c172; continue; }
  pc = 0x1113c159; continue;
 }
 0x1113c159 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c169); f_1113c6e8(cpu);
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c172; continue;
 }
 0x1113c172 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c182); f_1113c6e8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1113c6af; continue;
 }
 0x1113c18a => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x67u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113c3b2; continue; }
  pc = 0x1113c196; continue;
 }
 0x1113c196 => {
  { cpu.sub32(cpu.eax, 0x65u32); }
  if (cpu.sf == cpu.of) { pc = 0x1113c235; continue; }
  pc = 0x1113c19f; continue;
 }
 0x1113c19f => {
  { cpu.sub32(cpu.eax, 0x58u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113c293; continue; }
  pc = 0x1113c1a8; continue;
 }
 0x1113c1a8 => {
  if cpu.zf { pc = 0x1113c426; continue; }
  pc = 0x1113c1ae; continue;
 }
 0x1113c1ae => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x43u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c256; continue; }
  pc = 0x1113c1b7; continue;
 }
 0x1113c1b7 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c22b; continue; }
  pc = 0x1113c1bb; continue;
 }
 0x1113c1bb => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c22b; continue; }
  pc = 0x1113c1bf; continue;
 }
 0x1113c1bf => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xcu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1113c5b1; continue; }
  pc = 0x1113c1c8; continue;
 }
 0x1113c1c8 => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x830u16); }
  if !cpu.zf { pc = 0x1113c1d4; continue; }
  pc = 0x1113c1d0; continue;
 }
 0x1113c1d0 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c1d4; continue;
 }
 0x1113c1d4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1113c1e1; continue; }
  pc = 0x1113c1dc; continue;
 }
 0x1113c1dc => {
  { let v: u32 = 0x7fffffffu32; cpu.esi = v; }
  pc = 0x1113c1e1; continue;
 }
 0x1113c1e1 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c1ea); f_1113c786(cpu);
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x810u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113c3fa; continue; }
  pc = 0x1113c1fc; continue;
 }
 0x1113c1fc => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1113c209; continue; }
  pc = 0x1113c200; continue;
 }
 0x1113c200 => {
  { let v: u32 = cpu.r32(0x1118b9dcu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c209; continue;
 }
 0x1113c209 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x1113c212; continue;
 }
 0x1113c212 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1113c3f1; continue; }
  pc = 0x1113c21d; continue;
 }
 0x1113c21d => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x0u16); }
  if cpu.zf { pc = 0x1113c3f1; continue; }
  pc = 0x1113c227; continue;
 }
 0x1113c227 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1113c212; continue;
 }
 0x1113c22b => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_add(0x20u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x1113c235; continue;
 }
 0x1113c235 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x40u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x1113c319; continue; }
  pc = 0x1113c24a; continue;
 }
 0x1113c24a => {
  { let v: u32 = 0x6u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c327; continue;
 }
 0x1113c256 => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x830u16); }
  if !cpu.zf { pc = 0x1113c262; continue; }
  pc = 0x1113c25e; continue;
 }
 0x1113c25e => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c262; continue;
 }
 0x1113c262 => {
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x810u16); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x1113c2a9; continue; }
  pc = 0x1113c26e; continue;
 }
 0x1113c26e => {
  cpu.push(0x1113c273); f_1113c7a3(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c280); f_1114130e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1113c2bc; continue; }
  pc = 0x1113c28a; continue;
 }
 0x1113c28a => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c2bc; continue;
 }
 0x1113c293 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5au32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c2ca; continue; }
  pc = 0x1113c298; continue;
 }
 0x1113c298 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x9u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c262; continue; }
  pc = 0x1113c29d; continue;
 }
 0x1113c29d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c48c; continue; }
  pc = 0x1113c2a4; continue;
 }
 0x1113c2a4 => {
  pc = 0x1113c5b1; continue;
 }
 0x1113c2a9 => {
  cpu.push(0x1113c2ae); f_1113c786(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffdb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c2bc; continue;
 }
 0x1113c2bc => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c5b1; continue;
 }
 0x1113c2ca => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c2d3); f_1113c786(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113c30b; continue; }
  pc = 0x1113c2d8; continue;
 }
 0x1113c2d8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1113c30b; continue; }
  pc = 0x1113c2df; continue;
 }
 0x1113c2df => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x1113c2fc; continue; }
  pc = 0x1113c2e5; continue;
 }
 0x1113c2e5 => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c5b1; continue;
 }
 0x1113c2fc => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x1113c5ae; continue;
 }
 0x1113c30b => {
  { let v: u32 = cpu.r32(0x1118b9d8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x1113c3a7; continue;
 }
 0x1113c319 => {
  if !cpu.zf { pc = 0x1113c327; continue; }
  pc = 0x1113c31b; continue;
 }
 0x1113c31b => {
  { cpu.sub8((cpu.ebx as u8), 0x67u8); }
  if !cpu.zf { pc = 0x1113c327; continue; }
  pc = 0x1113c320; continue;
 }
 0x1113c320 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c327; continue;
 }
 0x1113c327 => {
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
  let t = cpu.r32(0x1118b9e0u32); cpu.push(0x1113c357); cpu.call(t);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0x80u32); cpu.esi = v; }
  if cpu.zf { pc = 0x1113c379; continue; }
  pc = 0x1113c365; continue;
 }
 0x1113c365 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1113c379; continue; }
  pc = 0x1113c36b; continue;
 }
 0x1113c36b => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1118b9ecu32); cpu.push(0x1113c378); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113c379; continue;
 }
 0x1113c379 => {
  { cpu.sub8((cpu.ebx as u8), 0x67u8); }
  if !cpu.zf { pc = 0x1113c390; continue; }
  pc = 0x1113c37e; continue;
 }
 0x1113c37e => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1113c390; continue; }
  pc = 0x1113c382; continue;
 }
 0x1113c382 => {
  { let v: u32 = 0xfffffdb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1118b9e4u32); cpu.push(0x1113c38f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113c390; continue;
 }
 0x1113c390 => {
  { cpu.sub8(cpu.r8(0xfffffdb8u32.wrapping_add(cpu.ebp)), 0x2du8); }
  if !cpu.zf { pc = 0x1113c3a6; continue; }
  pc = 0x1113c399; continue;
 }
 0x1113c399 => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffdb9u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c3a6; continue;
 }
 0x1113c3a6 => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1113c3a7; continue;
 }
 0x1113c3a7 => {
  cpu.push(0x1113c3ac); f_1113d710(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113c5ae; continue;
 }
 0x1113c3b2 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x69u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c48c; continue; }
  pc = 0x1113c3bb; continue;
 }
 0x1113c3bb => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c462; continue; }
  pc = 0x1113c3c4; continue;
 }
 0x1113c3c4 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c44f; continue; }
  pc = 0x1113c3cb; continue;
 }
 0x1113c3cb => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c41f; continue; }
  pc = 0x1113c3ce; continue;
 }
 0x1113c3ce => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c1d4; continue; }
  pc = 0x1113c3d7; continue;
 }
 0x1113c3d7 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c490; continue; }
  pc = 0x1113c3df; continue;
 }
 0x1113c3df => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1113c5b1; continue; }
  pc = 0x1113c3e8; continue;
 }
 0x1113c3e8 => {
  { let v: u32 = 0x27u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c42d; continue;
 }
 0x1113c3f1 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  pc = 0x1113c5ae; continue;
 }
 0x1113c3fa => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1113c407; continue; }
  pc = 0x1113c3fe; continue;
 }
 0x1113c3fe => {
  { let v: u32 = cpu.r32(0x1118b9d8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c407; continue;
 }
 0x1113c407 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x1113c409; continue;
 }
 0x1113c409 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1113c418; continue; }
  pc = 0x1113c410; continue;
 }
 0x1113c410 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1113c418; continue; }
  pc = 0x1113c415; continue;
 }
 0x1113c415 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1113c409; continue;
 }
 0x1113c418 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  pc = 0x1113c5ae; continue;
 }
 0x1113c41f => {
  { let v: u32 = 0x8u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c426; continue;
 }
 0x1113c426 => {
  { let v: u32 = 0x7u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c42d; continue;
 }
 0x1113c42d => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x80u8); }
  { let v: u32 = 0x10u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113c497; continue; }
  pc = 0x1113c43a; continue;
 }
 0x1113c43a => {
  { let v: u8 = cpu.r8(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x30u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x51u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x2u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c497; continue;
 }
 0x1113c44f => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x80u8); }
  { let v: u32 = 0x8u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113c497; continue; }
  pc = 0x1113c45c; continue;
 }
 0x1113c45c => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x2u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c497; continue;
 }
 0x1113c462 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c46b); f_1113c786(cpu);
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x20u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113c47b; continue; }
  pc = 0x1113c472; continue;
 }
 0x1113c472 => {
  { let v: u16 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113c480; continue;
 }
 0x1113c47b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113c480; continue;
 }
 0x1113c480 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c6af; continue;
 }
 0x1113c48c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x40u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c490; continue;
 }
 0x1113c490 => {
  { let v: u32 = 0xau32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c497; continue;
 }
 0x1113c497 => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x1113c4a9; continue; }
  pc = 0x1113c49d; continue;
 }
 0x1113c49d => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c4a6); f_1113c793(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113c4ea; continue;
 }
 0x1113c4a9 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x1113c4d0; continue; }
  pc = 0x1113c4af; continue;
 }
 0x1113c4af => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x1113c4c5; continue; }
  pc = 0x1113c4b9; continue;
 }
 0x1113c4b9 => {
  cpu.push(0x1113c4be); f_1113c786(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x1113c4c2; continue;
 }
 0x1113c4c2 => {
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  pc = 0x1113c4ea; continue;
 }
 0x1113c4c5 => {
  cpu.push(0x1113c4ca); f_1113c786(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  pc = 0x1113c4c2; continue;
 }
 0x1113c4d0 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  if cpu.zf { pc = 0x1113c4e2; continue; }
  pc = 0x1113c4da; continue;
 }
 0x1113c4da => {
  cpu.push(0x1113c4df); f_1113c786(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113c4c2; continue;
 }
 0x1113c4e2 => {
  cpu.push(0x1113c4e7); f_1113c786(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1113c4ea; continue;
 }
 0x1113c4ea => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x1113c50b; continue; }
  pc = 0x1113c4f0; continue;
 }
 0x1113c4f0 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113c50b; continue; }
  pc = 0x1113c4f4; continue;
 }
 0x1113c4f4 => {
  if (cpu.sf != cpu.of) { pc = 0x1113c4fa; continue; }
  pc = 0x1113c4f6; continue;
 }
 0x1113c4f6 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.cf { pc = 0x1113c50b; continue; }
  pc = 0x1113c4fa; continue;
 }
 0x1113c4fa => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.edx, 0x0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x1113c50f; continue;
 }
 0x1113c50b => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x1113c50f; continue;
 }
 0x1113c50f => {
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x1113c518; continue; }
  pc = 0x1113c515; continue;
 }
 0x1113c515 => {
  { let v: u32 = cpu.edi & 0x0u32; cpu.edi = v; }
  pc = 0x1113c518; continue;
 }
 0x1113c518 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x1113c527; continue; }
  pc = 0x1113c51e; continue;
 }
 0x1113c51e => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c52b; continue;
 }
 0x1113c527 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0xfffffff7u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c52b; continue;
 }
 0x1113c52b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  if !cpu.zf { pc = 0x1113c535; continue; }
  pc = 0x1113c531; continue;
 }
 0x1113c531 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c535; continue;
 }
 0x1113c535 => {
  { let v: u32 = 0xffffffb7u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c53b; continue;
 }
 0x1113c53b => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113c54b; continue; }
  pc = 0x1113c545; continue;
 }
 0x1113c545 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  if cpu.zf { pc = 0x1113c586; continue; }
  pc = 0x1113c54b; continue;
 }
 0x1113c54b => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113c55e); f_11141440(cpu);
  { let v = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x30u32); cpu.ebx = v; }
  { let v = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113c570); f_111413d0(cpu);
  { cpu.sub32(cpu.ebx, 0x39u32); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113c57c; continue; }
  pc = 0x1113c579; continue;
 }
 0x1113c579 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  pc = 0x1113c57c; continue;
 }
 0x1113c57c => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113c53b; continue;
 }
 0x1113c586 => {
  { let v: u32 = 0xffffffb7u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0x2u8); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113c5b1; continue; }
  pc = 0x1113c598; continue;
 }
 0x1113c598 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x30u8); }
  if !cpu.zf { pc = 0x1113c5a4; continue; }
  pc = 0x1113c5a0; continue;
 }
 0x1113c5a0 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113c5b1; continue; }
  pc = 0x1113c5a4; continue;
 }
 0x1113c5a4 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113c5ae; continue;
 }
 0x1113c5ae => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c5b1; continue;
 }
 0x1113c5b1 => {
  { cpu.sub32(cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1113c6af; continue; }
  pc = 0x1113c5bb; continue;
 }
 0x1113c5bb => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and8((cpu.ebx as u8), 0x40u8); }
  if cpu.zf { pc = 0x1113c5e9; continue; }
  pc = 0x1113c5c3; continue;
 }
 0x1113c5c3 => {
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1113c5ce; continue; }
  pc = 0x1113c5c8; continue;
 }
 0x1113c5c8 => {
  { let v: u8 = 0x2du8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c5e2; continue;
 }
 0x1113c5ce => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1113c5d9; continue; }
  pc = 0x1113c5d3; continue;
 }
 0x1113c5d3 => {
  { let v: u8 = 0x2bu8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c5e2; continue;
 }
 0x1113c5d9 => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1113c5e9; continue; }
  pc = 0x1113c5de; continue;
 }
 0x1113c5de => {
  { let v: u8 = 0x20u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c5e2; continue;
 }
 0x1113c5e2 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113c5e9; continue;
 }
 0x1113c5e9 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { cpu.and8((cpu.ebx as u8), 0xcu8); }
  if !cpu.zf { pc = 0x1113c609; continue; }
  pc = 0x1113c5f7; continue;
 }
 0x1113c5f7 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x1113c606); f_1113c71d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1113c609; continue;
 }
 0x1113c609 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffeau32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c61c); f_1113c74e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1113c63b; continue; }
  pc = 0x1113c624; continue;
 }
 0x1113c624 => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x1113c63b; continue; }
  pc = 0x1113c629; continue;
 }
 0x1113c629 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  cpu.push(0x1113c638); f_1113c71d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1113c63b; continue;
 }
 0x1113c63b => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113c682; continue; }
  pc = 0x1113c641; continue;
 }
 0x1113c641 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113c682; continue; }
  pc = 0x1113c647; continue;
 }
 0x1113c647 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x1113c650; continue;
 }
 0x1113c650 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.push(0x1113c65f); f_1114130e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113c697; continue; }
  pc = 0x1113c665; continue;
 }
 0x1113c665 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c676); f_1113c74e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113c650; continue; }
  pc = 0x1113c680; continue;
 }
 0x1113c680 => {
  pc = 0x1113c697; continue;
 }
 0x1113c682 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113c694); f_1113c74e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1113c697; continue;
 }
 0x1113c697 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x1113c6af; continue; }
  pc = 0x1113c69d; continue;
 }
 0x1113c69d => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x1113c6ac); f_1113c71d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1113c6af; continue;
 }
 0x1113c6af => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1113bfd3; continue; }
  pc = 0x1113c6c0; continue;
 }
 0x1113c6c0 => {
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
pub fn f_1113c6c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c6c8); }
 let mut pc: u32 = 0x1113c6c8;
 loop { match pc {
 0x1113c6c8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.rcl32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 17u32); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0xc0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = v; }
  cpu.unimplemented(0x1113c6d0, "Aaa");
  { let v: u8 = cpu.rcl8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 17u32); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.add32(cpu.eax, 0x13u32); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0xc21113c0u32.wrapping_add(cpu.edx)), cpu.edi); cpu.w32(0xc21113c0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.rcl8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 17u32); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.eax, 0xc18a1113u32); }
  { let v: u32 = cpu.adc32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.edx = v; }
  f_1113c6e8(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c6e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c6e8); }
 let mut pc: u32 = 0x1113c6e8;
 loop { match pc {
 0x1113c6e8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x4u32.wrapping_add(cpu.ecx))); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  if cpu.sf { pc = 0x1113c701; continue; }
  pc = 0x1113c6f3; continue;
 }
 0x1113c6f3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  pc = 0x1113c70c; continue;
 }
 0x1113c701 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113c70a); f_1113be8f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113c70c; continue;
 }
 0x1113c70c => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if !cpu.zf { pc = 0x1113c719; continue; }
  pc = 0x1113c714; continue;
 }
 0x1113c714 => {
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113c719 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c71d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c71d); }
 let mut pc: u32 = 0x1113c71d;
 loop { match pc {
 0x1113c71d => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113c74b; continue; }
  pc = 0x1113c72a; continue;
 }
 0x1113c72a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x1113c72e; continue;
 }
 0x1113c72e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1113c73c); f_1113c6e8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1113c74b; continue; }
  pc = 0x1113c744; continue;
 }
 0x1113c744 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113c72e; continue; }
  pc = 0x1113c74b; continue;
 }
 0x1113c74b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c74e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c74e); }
 let mut pc: u32 = 0x1113c74e;
 loop { match pc {
 0x1113c74e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113c782; continue; }
  pc = 0x1113c75c; continue;
 }
 0x1113c75c => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  pc = 0x1113c764; continue;
 }
 0x1113c764 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c773); f_1113c6e8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1113c782; continue; }
  pc = 0x1113c77b; continue;
 }
 0x1113c77b => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113c764; continue; }
  pc = 0x1113c782; continue;
 }
 0x1113c782 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c786(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c786); }
 let mut pc: u32 = 0x1113c786;
 loop { match pc {
 0x1113c786 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c793(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c793); }
 let mut pc: u32 = 0x1113c793;
 loop { match pc {
 0x1113c793 => {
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
pub fn f_1113c7a3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c7a3); }
 let mut pc: u32 = 0x1113c7a3;
 loop { match pc {
 0x1113c7a3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c7b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c7b1); }
 let mut pc: u32 = 0x1113c7b1;
 loop { match pc {
 0x1113c7b1 => {
  { let v = 0x30000u32; cpu.push(v); }
  { let v = 0x10000u32; cpu.push(v); }
  cpu.push(0x1113c7c0); f_111414ea(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c801(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c801); }
 let mut pc: u32 = 0x1113c801;
 loop { match pc {
 0x1113c7c3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.rf64(0x111586e0u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x111586d8u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0xfffffff0u32.wrapping_add(cpu.ebp)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffe8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153210u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x1113c7fd; continue; }
  pc = 0x1113c7f8; continue;
 }
 0x1113c7f8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113c7fd => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113c801 => {
  { let v = 0x11158704u32; cpu.push(v); }
  let t = cpu.r32(0x11153054u32); cpu.push(0x1113c80c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113c825; continue; }
  pc = 0x1113c810; continue;
 }
 0x1113c810 => {
  { let v = 0x111586e8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153050u32); cpu.push(0x1113c81c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113c825; continue; }
  pc = 0x1113c820; continue;
 }
 0x1113c820 => {
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x1113c824); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113c825 => {
  pc = 0x1113c7c3; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c82a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c82a); }
 let mut pc: u32 = 0x1113c82a;
 loop { match pc {
 0x1113c82a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c838); f_1113a797(cpu);
  { cpu.sub32(cpu.eax, 0x65u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113c86a; continue; }
  pc = 0x1113c83e; continue;
 }
 0x1113c83e => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113c857; continue; }
  pc = 0x1113c848; continue;
 }
 0x1113c848 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c853); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113c866; continue;
 }
 0x1113c857 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1113c866; continue;
 }
 0x1113c866 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113c83e; continue; }
  pc = 0x1113c86a; continue;
 }
 0x1113c86a => {
  { let v: u8 = cpu.r8(0x1118bc20u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1113c875; continue;
 }
 0x1113c875 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1113c875; continue; }
  pc = 0x1113c882; continue;
 }
 0x1113c882 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c884(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c884); }
 let mut pc: u32 = 0x1113c884;
 loop { match pc {
 0x1113c884 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1118bc20u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1113c8a0; continue; }
  pc = 0x1113c894; continue;
 }
 0x1113c894 => {
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1113c8a0; continue; }
  pc = 0x1113c898; continue;
 }
 0x1113c898 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1113c894; continue; }
  pc = 0x1113c8a0; continue;
 }
 0x1113c8a0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1113c8d1; continue; }
  pc = 0x1113c8a7; continue;
 }
 0x1113c8a7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1113c8ba; continue; }
  pc = 0x1113c8ad; continue;
 }
 0x1113c8ad => {
  { cpu.sub8((cpu.ecx as u8), 0x65u8); }
  if cpu.zf { pc = 0x1113c8ba; continue; }
  pc = 0x1113c8b2; continue;
 }
 0x1113c8b2 => {
  { cpu.sub8((cpu.ecx as u8), 0x45u8); }
  if cpu.zf { pc = 0x1113c8ba; continue; }
  pc = 0x1113c8b7; continue;
 }
 0x1113c8b7 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1113c8a7; continue;
 }
 0x1113c8ba => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x1113c8bc; continue;
 }
 0x1113c8bc => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if cpu.zf { pc = 0x1113c8bc; continue; }
  pc = 0x1113c8c2; continue;
 }
 0x1113c8c2 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x1113c8c7; continue; }
  pc = 0x1113c8c6; continue;
 }
 0x1113c8c6 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x1113c8c7; continue;
 }
 0x1113c8c7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x1113c8c7; continue; }
  pc = 0x1113c8d1; continue;
 }
 0x1113c8d1 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c8d2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c8d2); }
 let mut pc: u32 = 0x1113c8d2;
 loop { match pc {
 0x1113c8d2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153388u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x1113c8e7; continue; }
  pc = 0x1113c8e3; continue;
 }
 0x1113c8e3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113c8e7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c8ea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c8ea); }
 let mut pc: u32 = 0x1113c8ea;
 loop { match pc {
 0x1113c8ea => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  if cpu.zf { pc = 0x1113c913; continue; }
  pc = 0x1113c8f8; continue;
 }
 0x1113c8f8 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c901); f_111419ad(cpu);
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
 0x1113c913 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c91c); f_111419da(cpu);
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
pub fn f_1113c928(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c928); }
 let mut pc: u32 = 0x1113c928;
 loop { match pc {
 0x1113c928 => {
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
  cpu.push(0x1113c946); f_11141a7e(cpu);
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
  cpu.push(0x1113c96e); f_11141a07(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113c980); f_1113c989(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113c989(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113c989); }
 let mut pc: u32 = 0x1113c989;
 loop { match pc {
 0x1113c989 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x1113c9b7; continue; }
  pc = 0x1113c99c; continue;
 }
 0x1113c99c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113c9b5); f_1113cc2b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113c9b7; continue;
 }
 0x1113c9b7 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if !cpu.zf { pc = 0x1113c9c4; continue; }
  pc = 0x1113c9be; continue;
 }
 0x1113c9be => {
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x1113c9c4; continue;
 }
 0x1113c9c4 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113c9db; continue; }
  pc = 0x1113c9c9; continue;
 }
 0x1113c9c9 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1118bc20u32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113c9db; continue;
 }
 0x1113c9db => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  { let v = 0x11158710u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1113c9f3); f_11141b90(cpu);
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  if cpu.zf { pc = 0x1113c9ff; continue; }
  pc = 0x1113c9fc; continue;
 }
 0x1113c9fc => {
  { let v: u8 = 0x45u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113c9ff; continue;
 }
 0x1113c9ff => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if cpu.zf { pc = 0x1113ca44; continue; }
  pc = 0x1113ca08; continue;
 }
 0x1113ca08 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.sf { pc = 0x1113ca13; continue; }
  pc = 0x1113ca0e; continue;
 }
 0x1113ca0e => {
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113ca13; continue;
 }
 0x1113ca13 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0x64u32); }
  if (cpu.sf != cpu.of) { pc = 0x1113ca2a; continue; }
  pc = 0x1113ca19; continue;
 }
 0x1113ca19 => {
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
  pc = 0x1113ca2a; continue;
 }
 0x1113ca2a => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  if (cpu.sf != cpu.of) { pc = 0x1113ca41; continue; }
  pc = 0x1113ca30; continue;
 }
 0x1113ca30 => {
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
  pc = 0x1113ca41; continue;
 }
 0x1113ca41 => {
  { let v: u8 = cpu.add8(cpu.r8(0x1u32.wrapping_add(cpu.ecx)), (cpu.ebx as u8)); cpu.w8(0x1u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113ca44; continue;
 }
 0x1113ca44 => {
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
pub fn f_1113ca4b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113ca4b); }
 let mut pc: u32 = 0x1113ca4b;
 loop { match pc {
 0x1113ca4b => {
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
  cpu.push(0x1113ca69); f_11141a7e(cpu);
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
  cpu.push(0x1113ca88); f_11141a07(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113ca97); f_1113caa0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113caa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113caa0); }
 let mut pc: u32 = 0x1113caa0;
 loop { match pc {
 0x1113caa0 => {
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
  if cpu.zf { pc = 0x1113cad0; continue; }
  pc = 0x1113cab6; continue;
 }
 0x1113cab6 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x1113cad0; continue; }
  pc = 0x1113cabb; continue;
 }
 0x1113cabb => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x1u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113cad0; continue;
 }
 0x1113cad0 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  if !cpu.zf { pc = 0x1113cadd; continue; }
  pc = 0x1113cad7; continue;
 }
 0x1113cad7 => {
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  pc = 0x1113cadd; continue;
 }
 0x1113cadd => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113caf4; continue; }
  pc = 0x1113cae4; continue;
 }
 0x1113cae4 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113caec); f_1113cc2b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1113caf6; continue;
 }
 0x1113caf4 => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x1113caf6; continue;
 }
 0x1113caf6 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113cb40; continue; }
  pc = 0x1113cafc; continue;
 }
 0x1113cafc => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113cb04); f_1113cc2b(cpu);
  { let v: u8 = cpu.r8(0x1118bc20u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1113cb40; continue; }
  pc = 0x1113cb15; continue;
 }
 0x1113cb15 => {
  { cpu.sub8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x1113cb1f; continue; }
  pc = 0x1113cb1b; continue;
 }
 0x1113cb1b => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  pc = 0x1113cb26; continue;
 }
 0x1113cb1f => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x1113cb29; continue; }
  pc = 0x1113cb26; continue;
 }
 0x1113cb26 => {
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cb29; continue;
 }
 0x1113cb29 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113cb32); f_1113cc2b(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113cb3d); f_11141c80(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x1113cb40; continue;
 }
 0x1113cb40 => {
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
pub fn f_1113cb47(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113cb47); }
 let mut pc: u32 = 0x1113cb47;
 loop { match pc {
 0x1113cb47 => {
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
  cpu.push(0x1113cb67); f_11141a7e(cpu);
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
  cpu.push(0x1113cb89); f_11141a07(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, 0xfffffffcu32); }
  if (cpu.sf != cpu.of) { pc = 0x1113cbc0; continue; }
  pc = 0x1113cb9a; continue;
 }
 0x1113cb9a => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x1113cbc0; continue; }
  pc = 0x1113cb9e; continue;
 }
 0x1113cb9e => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1113cbac; continue; }
  pc = 0x1113cba2; continue;
 }
 0x1113cba2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x1113cba2; continue; }
  pc = 0x1113cba9; continue;
 }
 0x1113cba9 => {
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.edi)) & (cpu.eax as u8); cpu.w8(0xfffffffeu32.wrapping_add(cpu.edi), v); }
  pc = 0x1113cbac; continue;
 }
 0x1113cbac => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113cbbb); f_1113caa0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x1113cbd5; continue;
 }
 0x1113cbc0 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113cbd2); f_1113c989(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x1113cbd5; continue;
 }
 0x1113cbd5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113cbda(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113cbda); }
 let mut pc: u32 = 0x1113cbda;
 loop { match pc {
 0x1113cbda => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x65u32); }
  if cpu.zf { pc = 0x1113cc15; continue; }
  pc = 0x1113cbe3; continue;
 }
 0x1113cbe3 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x45u32); }
  if cpu.zf { pc = 0x1113cc15; continue; }
  pc = 0x1113cbe9; continue;
 }
 0x1113cbe9 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x66u32); }
  if !cpu.zf { pc = 0x1113cc02; continue; }
  pc = 0x1113cbef; continue;
 }
 0x1113cbef => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113cbfd); f_1113ca4b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113cc02 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113cc13); f_1113cb47(cpu);
  pc = 0x1113cc26; continue;
 }
 0x1113cc15 => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113cc26); f_1113c928(cpu);
  pc = 0x1113cc26; continue;
 }
 0x1113cc26 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113cc2b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113cc2b); }
 let mut pc: u32 = 0x1113cc2b;
 loop { match pc {
 0x1113cc2b => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1113cc4e; continue; }
  pc = 0x1113cc34; continue;
 }
 0x1113cc34 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113cc3f); f_1113d710(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113cc4a); f_11140c00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113cc4e; continue;
 }
 0x1113cc4e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113cc50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113cc50); }
 let mut pc: u32 = 0x1113cc50;
 loop { match pc {
 0x1113cc50 => {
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
  if cpu.zf { pc = 0x1113d656; continue; }
  pc = 0x1113cc75; continue;
 }
 0x1113cc75 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1113cc7f; continue;
 }
 0x1113cc7a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1113cc7f; continue;
 }
 0x1113cc7f => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113cc97; continue; }
  pc = 0x1113cc88; continue;
 }
 0x1113cc88 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113cc93); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113cca6; continue;
 }
 0x1113cc97 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x8u32; cpu.eax = v; }
  pc = 0x1113cca6; continue;
 }
 0x1113cca6 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1113cce0; continue; }
  pc = 0x1113ccaa; continue;
 }
 0x1113ccaa => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113ccb8); f_1113d6dd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113ccc0); f_1113d6c6(cpu);
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113cccb); f_1113a76f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1113ccce; continue;
 }
 0x1113ccce => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113cce0; continue; }
  pc = 0x1113ccd2; continue;
 }
 0x1113ccd2 => {
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113ccdd); f_1113a76f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113ccce; continue;
 }
 0x1113cce0 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x25u8); }
  if !cpu.zf { pc = 0x1113d5c2; continue; }
  pc = 0x1113cce9; continue;
 }
 0x1113cce9 => {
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
  pc = 0x1113cd17; continue;
 }
 0x1113cd17 => {
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) as u32; cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113cd34; continue; }
  pc = 0x1113cd25; continue;
 }
 0x1113cd25 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113cd30); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113cd43; continue;
 }
 0x1113cd34 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1113cd43; continue;
 }
 0x1113cd43 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113cd59; continue; }
  pc = 0x1113cd47; continue;
 }
 0x1113cd47 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cdbe; continue;
 }
 0x1113cd59 => {
  { cpu.sub32(cpu.ebx, 0x4eu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113cd9c; continue; }
  pc = 0x1113cd5e; continue;
 }
 0x1113cd5e => {
  if cpu.zf { pc = 0x1113cdbe; continue; }
  pc = 0x1113cd60; continue;
 }
 0x1113cd60 => {
  { cpu.sub32(cpu.ebx, 0x2au32); }
  if cpu.zf { pc = 0x1113cd97; continue; }
  pc = 0x1113cd65; continue;
 }
 0x1113cd65 => {
  { cpu.sub32(cpu.ebx, 0x46u32); }
  if cpu.zf { pc = 0x1113cdbe; continue; }
  pc = 0x1113cd6a; continue;
 }
 0x1113cd6a => {
  { cpu.sub32(cpu.ebx, 0x49u32); }
  if cpu.zf { pc = 0x1113cd79; continue; }
  pc = 0x1113cd6f; continue;
 }
 0x1113cd6f => {
  { cpu.sub32(cpu.ebx, 0x4cu32); }
  if !cpu.zf { pc = 0x1113cdab; continue; }
  pc = 0x1113cd74; continue;
 }
 0x1113cd74 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cdbe; continue;
 }
 0x1113cd79 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), 0x36u8); }
  if !cpu.zf { pc = 0x1113cdab; continue; }
  pc = 0x1113cd7f; continue;
 }
 0x1113cd7f => {
  { cpu.sub8(cpu.r8(0x2u32.wrapping_add(cpu.esi)), 0x34u8); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.esi); cpu.eax = v; }
  if !cpu.zf { pc = 0x1113cdab; continue; }
  pc = 0x1113cd88; continue;
 }
 0x1113cd88 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1113cdbe; continue;
 }
 0x1113cd97 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cdbe; continue;
 }
 0x1113cd9c => {
  { cpu.sub32(cpu.ebx, 0x68u32); }
  if cpu.zf { pc = 0x1113cdb8; continue; }
  pc = 0x1113cda1; continue;
 }
 0x1113cda1 => {
  { cpu.sub32(cpu.ebx, 0x6cu32); }
  if cpu.zf { pc = 0x1113cdb0; continue; }
  pc = 0x1113cda6; continue;
 }
 0x1113cda6 => {
  { cpu.sub32(cpu.ebx, 0x77u32); }
  if cpu.zf { pc = 0x1113cdb3; continue; }
  pc = 0x1113cdab; continue;
 }
 0x1113cdab => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cdbe; continue;
 }
 0x1113cdb0 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cdb3; continue;
 }
 0x1113cdb3 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cdbe; continue;
 }
 0x1113cdb8 => {
  { let v: u8 = cpu.dec8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cdbe; continue;
 }
 0x1113cdbe => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x1113cd17; continue; }
  pc = 0x1113cdc8; continue;
 }
 0x1113cdc8 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1113cde3; continue; }
  pc = 0x1113cdd1; continue;
 }
 0x1113cdd1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cde3; continue;
 }
 0x1113cde3 => {
  { let v: u8 = cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113ce01; continue; }
  pc = 0x1113cded; continue;
 }
 0x1113cded => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x53u8); }
  if cpu.zf { pc = 0x1113cdfd; continue; }
  pc = 0x1113cdf3; continue;
 }
 0x1113cdf3 => {
  { cpu.sub8((cpu.eax as u8), 0x43u8); }
  if cpu.zf { pc = 0x1113cdfd; continue; }
  pc = 0x1113cdf7; continue;
 }
 0x1113cdf7 => {
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) | 0xffu8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113ce01; continue;
 }
 0x1113cdfd => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113ce01; continue;
 }
 0x1113ce01 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi | 0x20u32; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x6eu32); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113ce3a; continue; }
  pc = 0x1113ce12; continue;
 }
 0x1113ce12 => {
  { cpu.sub32(cpu.esi, 0x63u32); }
  if cpu.zf { pc = 0x1113ce2b; continue; }
  pc = 0x1113ce17; continue;
 }
 0x1113ce17 => {
  { cpu.sub32(cpu.esi, 0x7bu32); }
  if cpu.zf { pc = 0x1113ce2b; continue; }
  pc = 0x1113ce1c; continue;
 }
 0x1113ce1c => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113ce28); f_1113d6dd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113ce36; continue;
 }
 0x1113ce2b => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113ce36); f_1113d6ac(cpu);
  pc = 0x1113ce36; continue;
 }
 0x1113ce36 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113ce3a; continue;
 }
 0x1113ce3a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x1113ce4a; continue; }
  pc = 0x1113ce41; continue;
 }
 0x1113ce41 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.zf { pc = 0x1113d626; continue; }
  pc = 0x1113ce4a; continue;
 }
 0x1113ce4a => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113d0b1; continue; }
  pc = 0x1113ce53; continue;
 }
 0x1113ce53 => {
  if cpu.zf { pc = 0x1113d363; continue; }
  pc = 0x1113ce59; continue;
 }
 0x1113ce59 => {
  { cpu.sub32(cpu.esi, 0x63u32); }
  if cpu.zf { pc = 0x1113d08e; continue; }
  pc = 0x1113ce62; continue;
 }
 0x1113ce62 => {
  { cpu.sub32(cpu.esi, 0x64u32); }
  if cpu.zf { pc = 0x1113d363; continue; }
  pc = 0x1113ce6b; continue;
 }
 0x1113ce6b => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113d0db; continue; }
  pc = 0x1113ce71; continue;
 }
 0x1113ce71 => {
  { cpu.sub32(cpu.esi, 0x67u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113ceae; continue; }
  pc = 0x1113ce76; continue;
 }
 0x1113ce76 => {
  { cpu.sub32(cpu.esi, 0x69u32); }
  if cpu.zf { pc = 0x1113ce96; continue; }
  pc = 0x1113ce7b; continue;
 }
 0x1113ce7b => {
  { cpu.sub32(cpu.esi, 0x6eu32); }
  if !cpu.zf { pc = 0x1113d0db; continue; }
  pc = 0x1113ce84; continue;
 }
 0x1113ce84 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x1113d591; continue; }
  pc = 0x1113ce91; continue;
 }
 0x1113ce91 => {
  pc = 0x1113d5b7; continue;
 }
 0x1113ce96 => {
  { let v = 0x64u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113ce99; continue;
 }
 0x1113ce99 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x1113d123; continue; }
  pc = 0x1113cea5; continue;
 }
 0x1113cea5 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d128; continue;
 }
 0x1113ceae => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xfffffe3cu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x1113ceca; continue; }
  pc = 0x1113cebc; continue;
 }
 0x1113cebc => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xfffffe3cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffe3du32.wrapping_add(cpu.ebp); cpu.esi = v; }
  pc = 0x1113cecf; continue;
 }
 0x1113ceca => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x1113cee6; continue; }
  pc = 0x1113cecf; continue;
 }
 0x1113cecf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113cede); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cee9; continue;
 }
 0x1113cee6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1113cee9; continue;
 }
 0x1113cee9 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113cef8; continue; }
  pc = 0x1113ceef; continue;
 }
 0x1113ceef => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x15du32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113ceff; continue; }
  pc = 0x1113cef8; continue;
 }
 0x1113cef8 => {
  { let v: u32 = 0x15du32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113ceff; continue;
 }
 0x1113ceff => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113cf14; continue; }
  pc = 0x1113cf08; continue;
 }
 0x1113cf08 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113cf10); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113cf1f; continue;
 }
 0x1113cf14 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1113cf1f; continue;
 }
 0x1113cf1f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113cf44; continue; }
  pc = 0x1113cf23; continue;
 }
 0x1113cf23 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113cf44; continue; }
  pc = 0x1113cf2d; continue;
 }
 0x1113cf2d => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113cf3c); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113ceff; continue;
 }
 0x1113cf44 => {
  { cpu.sub8(cpu.r8(0x1118bc20u32), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x1113cfb2; continue; }
  pc = 0x1113cf4c; continue;
 }
 0x1113cf4c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113cfb2; continue; }
  pc = 0x1113cf56; continue;
 }
 0x1113cf56 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113cf5f); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x1118bc20u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1113cf6d; continue;
 }
 0x1113cf6d => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113cf82; continue; }
  pc = 0x1113cf76; continue;
 }
 0x1113cf76 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113cf7e); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113cf8d; continue;
 }
 0x1113cf82 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1113cf8d; continue;
 }
 0x1113cf8d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113cfb2; continue; }
  pc = 0x1113cf91; continue;
 }
 0x1113cf91 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113cfb2; continue; }
  pc = 0x1113cf9b; continue;
 }
 0x1113cf9b => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113cfaa); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113cf6d; continue;
 }
 0x1113cfb2 => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113d04a; continue; }
  pc = 0x1113cfbc; continue;
 }
 0x1113cfbc => {
  { cpu.sub32(cpu.ebx, 0x65u32); }
  if cpu.zf { pc = 0x1113cfca; continue; }
  pc = 0x1113cfc1; continue;
 }
 0x1113cfc1 => {
  { cpu.sub32(cpu.ebx, 0x45u32); }
  if !cpu.zf { pc = 0x1113d04a; continue; }
  pc = 0x1113cfca; continue;
 }
 0x1113cfca => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113d04a; continue; }
  pc = 0x1113cfd4; continue;
 }
 0x1113cfd4 => {
  { let v: u8 = 0x65u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113cfe1); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1113cff1; continue; }
  pc = 0x1113cfec; continue;
 }
 0x1113cfec => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1113cff6; continue;
 }
 0x1113cff1 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x1113d014; continue; }
  pc = 0x1113cff6; continue;
 }
 0x1113cff6 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113d005; continue; }
  pc = 0x1113d000; continue;
 }
 0x1113d000 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d014; continue;
 }
 0x1113d005 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113d00e); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d014; continue;
 }
 0x1113d014 => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113d029; continue; }
  pc = 0x1113d01d; continue;
 }
 0x1113d01d => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d025); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d034; continue;
 }
 0x1113d029 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1113d034; continue;
 }
 0x1113d034 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113d04a; continue; }
  pc = 0x1113d038; continue;
 }
 0x1113d038 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113d04a; continue; }
  pc = 0x1113d042; continue;
 }
 0x1113d042 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1113d005; continue;
 }
 0x1113d04a => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d054); f_1113d6c6(cpu);
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113d656; continue; }
  pc = 0x1113d060; continue;
 }
 0x1113d060 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113d5b7; continue; }
  pc = 0x1113d06a; continue;
 }
 0x1113d06a => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xfffffe3cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1118b9e8u32); cpu.push(0x1113d086); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1113d5b7; continue;
 }
 0x1113d08e => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if !cpu.zf { pc = 0x1113d09d; continue; }
  pc = 0x1113d093; continue;
 }
 0x1113d093 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d09d; continue;
 }
 0x1113d09d => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113d0a7; continue; }
  pc = 0x1113d0a3; continue;
 }
 0x1113d0a3 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d0a7; continue;
 }
 0x1113d0a7 => {
  { let v: u32 = 0x1118ba00u32; cpu.edi = v; }
  pc = 0x1113d1bc; continue;
 }
 0x1113d0b1 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x70u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113d35f; continue; }
  pc = 0x1113d0bc; continue;
 }
 0x1113d0bc => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113d1ad; continue; }
  pc = 0x1113d0c5; continue;
 }
 0x1113d0c5 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1113d363; continue; }
  pc = 0x1113d0cd; continue;
 }
 0x1113d0cd => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113ce99; continue; }
  pc = 0x1113d0d6; continue;
 }
 0x1113d0d6 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113d0ff; continue; }
  pc = 0x1113d0db; continue;
 }
 0x1113d0db => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x1113d626; continue; }
  pc = 0x1113d0e7; continue;
 }
 0x1113d0e7 => {
  { let v: u8 = cpu.dec8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113d5b7; continue; }
  pc = 0x1113d0f4; continue;
 }
 0x1113d0f4 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d5b7; continue;
 }
 0x1113d0ff => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113d109; continue; }
  pc = 0x1113d105; continue;
 }
 0x1113d105 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d109; continue;
 }
 0x1113d109 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x5eu8); }
  if !cpu.zf { pc = 0x1113d1c0; continue; }
  pc = 0x1113d119; continue;
 }
 0x1113d119 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x1113d1bc; continue;
 }
 0x1113d123 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x1113d14a; continue; }
  pc = 0x1113d128; continue;
 }
 0x1113d128 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1113d139; continue; }
  pc = 0x1113d12d; continue;
 }
 0x1113d12d => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113d139; continue; }
  pc = 0x1113d133; continue;
 }
 0x1113d133 => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d14a; continue;
 }
 0x1113d139 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113d144); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d14a; continue;
 }
 0x1113d14a => {
  { cpu.sub32(cpu.ebx, 0x30u32); }
  if !cpu.zf { pc = 0x1113d398; continue; }
  pc = 0x1113d153; continue;
 }
 0x1113d153 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113d15e); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub8((cpu.ebx as u8), 0x78u8); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113d198; continue; }
  pc = 0x1113d169; continue;
 }
 0x1113d169 => {
  { cpu.sub8((cpu.ebx as u8), 0x58u8); }
  if cpu.zf { pc = 0x1113d198; continue; }
  pc = 0x1113d16e; continue;
 }
 0x1113d16e => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113d182; continue; }
  pc = 0x1113d17a; continue;
 }
 0x1113d17a => {
  { let v = 0x6fu32; cpu.push(v); }
  pc = 0x1113d17c; continue;
 }
 0x1113d17c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113d398; continue;
 }
 0x1113d182 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d18e); f_1113d6c6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1113d395; continue;
 }
 0x1113d198 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113d1a3); f_1113d6ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x78u32; cpu.push(v); }
  pc = 0x1113d17c; continue;
 }
 0x1113d1ad => {
  { cpu.sub8(cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113d1b7; continue; }
  pc = 0x1113d1b3; continue;
 }
 0x1113d1b3 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d1b7; continue;
 }
 0x1113d1b7 => {
  { let v: u32 = 0x1118b9f8u32; cpu.edi = v; }
  pc = 0x1113d1bc; continue;
 }
 0x1113d1bc => {
  { let v: u8 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebp)) | 0xffu8; cpu.w8(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d1c0; continue;
 }
 0x1113d1c0 => {
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113d1cd); f_11141c80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x7bu32); }
  if !cpu.zf { pc = 0x1113d1e4; continue; }
  pc = 0x1113d1d6; continue;
 }
 0x1113d1d6 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x5du8); }
  if !cpu.zf { pc = 0x1113d1e4; continue; }
  pc = 0x1113d1db; continue;
 }
 0x1113d1db => {
  { let v: u8 = 0x5du8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = 0x20u8; cpu.w8(0xffffffa7u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d1e7; continue;
 }
 0x1113d1e4 => {
  { let v: u8 = cpu.r8(0xffffffcbu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1113d1e7; continue;
 }
 0x1113d1e7 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x5du8); }
  if cpu.zf { pc = 0x1113d24c; continue; }
  pc = 0x1113d1ed; continue;
 }
 0x1113d1ed => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x2du8); }
  if !cpu.zf { pc = 0x1113d233; continue; }
  pc = 0x1113d1f2; continue;
 }
 0x1113d1f2 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1113d233; continue; }
  pc = 0x1113d1f6; continue;
 }
 0x1113d1f6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x5du8); }
  if cpu.zf { pc = 0x1113d233; continue; }
  pc = 0x1113d1fd; continue;
 }
 0x1113d1fd => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.edx as u8), (cpu.ecx as u8)); }
  if !cpu.cf { pc = 0x1113d206; continue; }
  pc = 0x1113d202; continue;
 }
 0x1113d202 => {
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1113d20a; continue;
 }
 0x1113d206 => {
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1113d20a; continue;
 }
 0x1113d20a => {
  { cpu.sub8((cpu.edx as u8), (cpu.eax as u8)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113d22f; continue; }
  pc = 0x1113d20e; continue;
 }
 0x1113d20e => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1113d217; continue;
 }
 0x1113d217 => {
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
  if !cpu.zf { pc = 0x1113d217; continue; }
  pc = 0x1113d22f; continue;
 }
 0x1113d22f => {
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1113d1e7; continue;
 }
 0x1113d233 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xffffff9cu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113d1e7; continue;
 }
 0x1113d24c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x0u8); }
  if cpu.zf { pc = 0x1113d656; continue; }
  pc = 0x1113d255; continue;
 }
 0x1113d255 => {
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x7bu32); }
  if !cpu.zf { pc = 0x1113d25e; continue; }
  pc = 0x1113d25b; continue;
 }
 0x1113d25b => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d25e; continue;
 }
 0x1113d25e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113d273); f_1113d6c6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d275; continue;
 }
 0x1113d275 => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113d289; continue; }
  pc = 0x1113d27b; continue;
 }
 0x1113d27b => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113d325; continue; }
  pc = 0x1113d289; continue;
 }
 0x1113d289 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113d292); f_1113d6ac(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113d319; continue; }
  pc = 0x1113d29b; continue;
 }
 0x1113d29b => {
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
  if cpu.zf { pc = 0x1113d319; continue; }
  pc = 0x1113d2b9; continue;
 }
 0x1113d2b9 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113d311; continue; }
  pc = 0x1113d2bf; continue;
 }
 0x1113d2bf => {
  { cpu.sub8(cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x1113d306; continue; }
  pc = 0x1113d2c5; continue;
 }
 0x1113d2c5 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x1113d2e5; continue; }
  pc = 0x1113d2d8; continue;
 }
 0x1113d2d8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113d2e1); f_1113d6ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d2e5; continue;
 }
 0x1113d2e5 => {
  { let v = cpu.r32(0x1118bc1cu32); cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc2u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113d2f8); f_11141ce1(cpu);
  { let v: u16 = cpu.r16(0xffffffc2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1113d309; continue;
 }
 0x1113d306 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1113d309; continue;
 }
 0x1113d309 => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d275; continue;
 }
 0x1113d311 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d275; continue;
 }
 0x1113d319 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113d323); f_1113d6c6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d325; continue;
 }
 0x1113d325 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if cpu.zf { pc = 0x1113d656; continue; }
  pc = 0x1113d32e; continue;
 }
 0x1113d32e => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113d5b7; continue; }
  pc = 0x1113d338; continue;
 }
 0x1113d338 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)), 0x63u32); }
  if cpu.zf { pc = 0x1113d5b7; continue; }
  pc = 0x1113d345; continue;
 }
 0x1113d345 => {
  { cpu.sub8(cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x1113d357; continue; }
  pc = 0x1113d34e; continue;
 }
 0x1113d34e => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113d5b7; continue;
 }
 0x1113d357 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113d5b7; continue;
 }
 0x1113d35f => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d363; continue;
 }
 0x1113d363 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x1113d371; continue; }
  pc = 0x1113d36b; continue;
 }
 0x1113d36b => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffe9u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d376; continue;
 }
 0x1113d371 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x1113d398; continue; }
  pc = 0x1113d376; continue;
 }
 0x1113d376 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1113d387; continue; }
  pc = 0x1113d37b; continue;
 }
 0x1113d37b => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113d387; continue; }
  pc = 0x1113d381; continue;
 }
 0x1113d381 => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d398; continue;
 }
 0x1113d387 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113d392); f_1113d6ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1113d395; continue;
 }
 0x1113d395 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d398; continue;
 }
 0x1113d398 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113d4b1; continue; }
  pc = 0x1113d3a2; continue;
 }
 0x1113d3a2 => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113d48f; continue; }
  pc = 0x1113d3ac; continue;
 }
 0x1113d3ac => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  if !cpu.zf { pc = 0x1113d400; continue; }
  pc = 0x1113d3b1; continue;
 }
 0x1113d3b1 => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113d3c9; continue; }
  pc = 0x1113d3ba; continue;
 }
 0x1113d3ba => {
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d3c5); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d3d6; continue;
 }
 0x1113d3c9 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  pc = 0x1113d3d6; continue;
 }
 0x1113d3d6 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113d481; continue; }
  pc = 0x1113d3de; continue;
 }
 0x1113d3de => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.push(0x1113d3ec); f_11141e10(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113d3f8); f_1113d675(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d453; continue;
 }
 0x1113d400 => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113d415; continue; }
  pc = 0x1113d409; continue;
 }
 0x1113d409 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d411); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d420; continue;
 }
 0x1113d415 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1113d420; continue;
 }
 0x1113d420 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113d481; continue; }
  pc = 0x1113d424; continue;
 }
 0x1113d424 => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if !cpu.zf { pc = 0x1113d43e; continue; }
  pc = 0x1113d429; continue;
 }
 0x1113d429 => {
  { cpu.sub32(cpu.ebx, 0x38u32); }
  if (cpu.sf == cpu.of) { pc = 0x1113d481; continue; }
  pc = 0x1113d42e; continue;
 }
 0x1113d42e => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.push(0x1113d43c); f_11141e10(cpu);
  pc = 0x1113d44d; continue;
 }
 0x1113d43e => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113d44d); f_1113d8f0(cpu);
  pc = 0x1113d44d; continue;
 }
 0x1113d44d => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d453; continue;
 }
 0x1113d453 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.add32(cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)), cpu.eax); cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edx); cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113d46b; continue; }
  pc = 0x1113d466; continue;
 }
 0x1113d466 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113d48f; continue; }
  pc = 0x1113d46b; continue;
 }
 0x1113d46b => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113d476); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d3ac; continue;
 }
 0x1113d481 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d48d); f_1113d6c6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d48f; continue;
 }
 0x1113d48f => {
  { cpu.sub8(cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x1113d575; continue; }
  pc = 0x1113d499; continue;
 }
 0x1113d499 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d575; continue;
 }
 0x1113d4b1 => {
  { cpu.sub8(cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113d56d; continue; }
  pc = 0x1113d4bb; continue;
 }
 0x1113d4bb => {
  { cpu.sub32(cpu.esi, 0x78u32); }
  if cpu.zf { pc = 0x1113d4ff; continue; }
  pc = 0x1113d4c0; continue;
 }
 0x1113d4c0 => {
  { cpu.sub32(cpu.esi, 0x70u32); }
  if cpu.zf { pc = 0x1113d4ff; continue; }
  pc = 0x1113d4c5; continue;
 }
 0x1113d4c5 => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113d4da; continue; }
  pc = 0x1113d4ce; continue;
 }
 0x1113d4ce => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d4d6); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d4e5; continue;
 }
 0x1113d4da => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1113d4e5; continue;
 }
 0x1113d4e5 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113d55f; continue; }
  pc = 0x1113d4e9; continue;
 }
 0x1113d4e9 => {
  { cpu.sub32(cpu.esi, 0x6fu32); }
  if !cpu.zf { pc = 0x1113d4f8; continue; }
  pc = 0x1113d4ee; continue;
 }
 0x1113d4ee => {
  { cpu.sub32(cpu.ebx, 0x38u32); }
  if (cpu.sf == cpu.of) { pc = 0x1113d55f; continue; }
  pc = 0x1113d4f3; continue;
 }
 0x1113d4f3 => {
  { let v: u32 = cpu.shl32(cpu.edi, 3u32); cpu.edi = v; }
  pc = 0x1113d537; continue;
 }
 0x1113d4f8 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 1u32); cpu.edi = v; }
  pc = 0x1113d537; continue;
 }
 0x1113d4ff => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113d517; continue; }
  pc = 0x1113d508; continue;
 }
 0x1113d508 => {
  { let v = 0x80u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d513); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d524; continue;
 }
 0x1113d517 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  pc = 0x1113d524; continue;
 }
 0x1113d524 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113d55f; continue; }
  pc = 0x1113d528; continue;
 }
 0x1113d528 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 4u32); cpu.edi = v; }
  cpu.push(0x1113d531); f_1113d675(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d537; continue;
 }
 0x1113d537 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edi = v; }
  if cpu.zf { pc = 0x1113d549; continue; }
  pc = 0x1113d544; continue;
 }
 0x1113d544 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113d56d; continue; }
  pc = 0x1113d549; continue;
 }
 0x1113d549 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113d554); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d4bb; continue;
 }
 0x1113d55f => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d56b); f_1113d6c6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d56d; continue;
 }
 0x1113d56d => {
  { cpu.sub8(cpu.r8(0xffffffe9u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x1113d575; continue; }
  pc = 0x1113d573; continue;
 }
 0x1113d573 => {
  { let v: u32 = cpu.neg32(cpu.edi); cpu.edi = v; }
  pc = 0x1113d575; continue;
 }
 0x1113d575 => {
  { cpu.sub32(cpu.esi, 0x46u32); }
  if !cpu.zf { pc = 0x1113d57e; continue; }
  pc = 0x1113d57a; continue;
 }
 0x1113d57a => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d57e; continue;
 }
 0x1113d57e => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113d656; continue; }
  pc = 0x1113d588; continue;
 }
 0x1113d588 => {
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113d5b7; continue; }
  pc = 0x1113d58e; continue;
 }
 0x1113d58e => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d591; continue;
 }
 0x1113d591 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1113d5a7; continue; }
  pc = 0x1113d597; continue;
 }
 0x1113d597 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113d5b7; continue;
 }
 0x1113d5a7 => {
  { cpu.sub8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x1113d5b4; continue; }
  pc = 0x1113d5b0; continue;
 }
 0x1113d5b0 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113d5b7; continue;
 }
 0x1113d5b4 => {
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113d5b7; continue;
 }
 0x1113d5b7 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffebu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x1113d604; continue;
 }
 0x1113d5c2 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113d5cb); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1113d631; continue; }
  pc = 0x1113d5dc; continue;
 }
 0x1113d5dc => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x1113d604; continue; }
  pc = 0x1113d5ec; continue;
 }
 0x1113d5ec => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113d5f5); f_1113d6ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1113d63f; continue; }
  pc = 0x1113d601; continue;
 }
 0x1113d601 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d604; continue;
 }
 0x1113d604 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1113d61a; continue; }
  pc = 0x1113d60a; continue;
 }
 0x1113d60a => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x25u8); }
  if !cpu.zf { pc = 0x1113d65c; continue; }
  pc = 0x1113d60f; continue;
 }
 0x1113d60f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x6eu8); }
  if !cpu.zf { pc = 0x1113d65c; continue; }
  pc = 0x1113d618; continue;
 }
 0x1113d618 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1113d61a; continue;
 }
 0x1113d61a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x1113cc7a; continue; }
  pc = 0x1113d624; continue;
 }
 0x1113d624 => {
  pc = 0x1113d656; continue;
 }
 0x1113d626 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x1113d636; continue;
 }
 0x1113d631 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x1113d636; continue;
 }
 0x1113d636 => {
  cpu.push(0x1113d63b); f_1113d6c6(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d656; continue;
 }
 0x1113d63f => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113d649); f_1113d6c6(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d653); f_1113d6c6(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1113d656; continue;
 }
 0x1113d656 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1113d66d; continue; }
  pc = 0x1113d65c; continue;
 }
 0x1113d65c => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113d670; continue; }
  pc = 0x1113d663; continue;
 }
 0x1113d663 => {
  { cpu.sub8(cpu.r8(0xffffffebu32.wrapping_add(cpu.ebp)), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x1113d670; continue; }
  pc = 0x1113d668; continue;
 }
 0x1113d668 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1113d670; continue;
 }
 0x1113d66d => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1113d670; continue;
 }
 0x1113d670 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113d675(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d675); }
 let mut pc: u32 = 0x1113d675;
 loop { match pc {
 0x1113d675 => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  { let v = cpu.esi; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113d68f; continue; }
  pc = 0x1113d67f; continue;
 }
 0x1113d67f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113d68b); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d69e; continue;
 }
 0x1113d68f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1113d69e; continue;
 }
 0x1113d69e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113d6a8; continue; }
  pc = 0x1113d6a2; continue;
 }
 0x1113d6a2 => {
  { let v: u32 = cpu.esi & 0xffffffdfu32; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0x7u32); cpu.esi = v; }
  pc = 0x1113d6a8; continue;
 }
 0x1113d6a8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113d6ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d6ac); }
 let mut pc: u32 = 0x1113d6ac;
 loop { match pc {
 0x1113d6ac => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x4u32.wrapping_add(cpu.edx))); cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  if cpu.sf { pc = 0x1113d6be; continue; }
  pc = 0x1113d6b5; continue;
 }
 0x1113d6b5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113d6be => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1113d6c4); f_11141e2f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113d6c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d6c6); }
 let mut pc: u32 = 0x1113d6c6;
 loop { match pc {
 0x1113d6c6 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1113d6dc; continue; }
  pc = 0x1113d6cd; continue;
 }
 0x1113d6cd => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x1113d6da); f_11141f0b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113d6dc; continue;
 }
 0x1113d6dc => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113d6dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d6dd); }
 let mut pc: u32 = 0x1113d6dd;
 loop { match pc {
 0x1113d6dd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1113d6e3; continue;
 }
 0x1113d6e3 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1113d6ee); f_1113d6ac(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113d6f6); f_1113a76f(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113d6e3; continue; }
  pc = 0x1113d6fc; continue;
 }
 0x1113d6fc => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113d710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d710); }
 let mut pc: u32 = 0x1113d710;
 loop { match pc {
 0x1113d710 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x1113d730; continue; }
  pc = 0x1113d71c; continue;
 }
 0x1113d71c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1113d763; continue; }
  pc = 0x1113d723; continue;
 }
 0x1113d723 => {
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x1113d71c; continue; }
  pc = 0x1113d72b; continue;
 }
 0x1113d72b => {
  { let v: u32 = cpu.eax.wrapping_add(0x0u32); cpu.eax = v; }
  pc = 0x1113d730; continue;
 }
 0x1113d730 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x1113d730; continue; }
  pc = 0x1113d748; continue;
 }
 0x1113d748 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1113d781; continue; }
  pc = 0x1113d74f; continue;
 }
 0x1113d74f => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x1113d777; continue; }
  pc = 0x1113d753; continue;
 }
 0x1113d753 => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x1113d76d; continue; }
  pc = 0x1113d75a; continue;
 }
 0x1113d75a => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x1113d763; continue; }
  pc = 0x1113d761; continue;
 }
 0x1113d761 => {
  pc = 0x1113d730; continue;
 }
 0x1113d763 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113d76d => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113d777 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113d781 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113d794(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d794); }
 let mut pc: u32 = 0x1113d794;
 loop { match pc {
 0x1113d794 => {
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
  if !cpu.zf { pc = 0x1113d834; continue; }
  pc = 0x1113d7b2; continue;
 }
 0x1113d7b2 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  pc = 0x1113d7c7; continue;
 }
 0x1113d7c7 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1113d82d; continue; }
  pc = 0x1113d7cc; continue;
 }
 0x1113d7cc => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))), 0x0u32); }
  if cpu.zf { pc = 0x1113d81b; continue; }
  pc = 0x1113d7d6; continue;
 }
 0x1113d7d6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x1113d7df); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1113d81b; continue; }
  pc = 0x1113d7e8; continue;
 }
 0x1113d7e8 => {
  if cpu.sf { pc = 0x1113d826; continue; }
  pc = 0x1113d7ea; continue;
 }
 0x1113d7ea => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d7f3); f_11139bc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d800); f_11139c02(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x1113d811); f_11139c96(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.push(0x1113d81b); cpu.call(t);
  pc = 0x1113d81b; continue;
 }
 0x1113d81b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  pc = 0x1113d7c7; continue;
 }
 0x1113d826 => {
  { let v: u32 = 0x0u32; cpu.eax = v; }
  pc = 0x1113d849; continue;
 }
 0x1113d82d => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1113d849; continue;
 }
 0x1113d834 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113d840); f_11139c02(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1113d849; continue;
 }
 0x1113d849 => {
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
pub fn f_1113d86c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d86c); }
 let mut pc: u32 = 0x1113d86c;
 loop { match pc {
 0x1113d86c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113d88a; continue; }
  pc = 0x1113d87e; continue;
 }
 0x1113d87e => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))) as u32; cpu.eax = v; }
  pc = 0x1113d8dc; continue;
 }
 0x1113d88a => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ecx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(2))), 0x80u8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x1113d8af; continue; }
  pc = 0x1113d8a1; continue;
 }
 0x1113d8a1 => {
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x1113d8b8; continue;
 }
 0x1113d8af => {
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x1113d8b8; continue;
 }
 0x1113d8b8 => {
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
  cpu.push(0x1113d8cf); f_11141f79(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113d8d8; continue; }
  pc = 0x1113d8d6; continue;
 }
 0x1113d8d6 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113d8d8 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  pc = 0x1113d8dc; continue;
 }
 0x1113d8dc => {
  { let v: u32 = cpu.and32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113d8f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d8f0); }
 let mut pc: u32 = 0x1113d8f0;
 loop { match pc {
 0x1113d8f0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113d909; continue; }
  pc = 0x1113d900; continue;
 }
 0x1113d900 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.mul32(v); }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 0x1113d909 => {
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
pub fn f_1113d924(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d924); }
 let mut pc: u32 = 0x1113d924;
 loop { match pc {
 0x1113d924 => {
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
  cpu.push(0x1113d945); f_111420c2(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1113d95c; continue; }
  pc = 0x1113d94f; continue;
 }
 0x1113d94f => {
  { let v: u32 = 0x200u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113d98a; continue;
 }
 0x1113d95c => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113d969); f_11141981(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113d975; continue; }
  pc = 0x1113d970; continue;
 }
 0x1113d970 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1113d97a; continue; }
  pc = 0x1113d975; continue;
 }
 0x1113d975 => {
  { let v: u32 = 0x80u32; cpu.edi = v; }
  pc = 0x1113d97a; continue;
 }
 0x1113d97a => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1113d984; continue; }
  pc = 0x1113d97f; continue;
 }
 0x1113d97f => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1113d98a; continue; }
  pc = 0x1113d984; continue;
 }
 0x1113d984 => {
  { let v: u32 = cpu.edi | 0x100u32; cpu.edi = v; }
  pc = 0x1113d98a; continue;
 }
 0x1113d98a => {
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
pub fn f_1113d9a3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d9a3); }
 let mut pc: u32 = 0x1113d9a3;
 loop { match pc {
 0x1113d9a3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x1118c518u32), 0x0u32); }
  if !cpu.zf { pc = 0x1113d9d8; continue; }
  pc = 0x1113d9af; continue;
 }
 0x1113d9af => {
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
  cpu.push(0x1113d9d3); f_1113df59(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113d9d8 => {
  cpu.push(0x1113d9dd); f_11142606(cpu);
  { let v = 0xffffu32; cpu.push(v); }
  { let v: u32 = 0x21u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113d9f0); f_1113e1ce(cpu);
  { let v = cpu.rf64(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113d9f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113d9f7); }
 let mut pc: u32 = 0x1113d9f7;
 loop { match pc {
 0x1113d9f7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x58u32); cpu.esp = v; }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0x18u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113da0c); f_1113dd42(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113da35; continue; }
  pc = 0x1113da13; continue;
 }
 0x1113da13 => {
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
  cpu.push(0x1113da32); f_1113da8f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x1113da35; continue;
 }
 0x1113da35 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113da3d); f_1113e02e(cpu);
  { cpu.sub32(cpu.r32(0x1118c518u32), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113da73; continue; }
  pc = 0x1113da47; continue;
 }
 0x1113da47 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113da73; continue; }
  pc = 0x1113da4b; continue;
 }
 0x1113da4b => {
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
  cpu.push(0x1113da6e); f_1113df59(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113da73 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113da79); f_1113dfe1(cpu);
  { let v: u32 = 0xffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113da88); f_1113e1ce(cpu);
  { let v = cpu.rf64(0x18u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113da8f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113da8f); }
 let mut pc: u32 = 0x1113da8f;
 loop { match pc {
 0x1113da8f => {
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
  if cpu.zf { pc = 0x1113dac1; continue; }
  pc = 0x1113dab4; continue;
 }
 0x1113dab4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc000008fu32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113dac1; continue;
 }
 0x1113dac1 => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1113dad4; continue; }
  pc = 0x1113dac6; continue;
 }
 0x1113dac6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000093u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x2u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113dad4; continue;
 }
 0x1113dad4 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1113dae6; continue; }
  pc = 0x1113dad8; continue;
 }
 0x1113dad8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000091u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x4u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113dae6; continue;
 }
 0x1113dae6 => {
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1113daf9; continue; }
  pc = 0x1113daeb; continue;
 }
 0x1113daeb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc000008eu32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x8u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113daf9; continue;
 }
 0x1113daf9 => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1113db0c; continue; }
  pc = 0x1113dafe; continue;
 }
 0x1113dafe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xc0000090u32; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | 0x10u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113db0c; continue;
 }
 0x1113db0c => {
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
  cpu.push(0x1113db8a); f_1113e1b1(cpu);
  { cpu.and8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1113db95; continue; }
  pc = 0x1113db8e; continue;
 }
 0x1113db8e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x10u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113db95; continue;
 }
 0x1113db95 => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x1113dba0; continue; }
  pc = 0x1113db99; continue;
 }
 0x1113db99 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x8u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113dba0; continue;
 }
 0x1113dba0 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x1113dbab; continue; }
  pc = 0x1113dba4; continue;
 }
 0x1113dba4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x4u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113dbab; continue;
 }
 0x1113dbab => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x1113dbb5; continue; }
  pc = 0x1113dbaf; continue;
 }
 0x1113dbaf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113dbb5; continue;
 }
 0x1113dbb5 => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x1113dbbf; continue; }
  pc = 0x1113dbb9; continue;
 }
 0x1113dbb9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)) | cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  pc = 0x1113dbbf; continue;
 }
 0x1113dbbf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0xc00u32; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  if cpu.zf { pc = 0x1113dbfe; continue; }
  pc = 0x1113dbca; continue;
 }
 0x1113dbca => {
  { cpu.sub32(cpu.eax, 0x400u32); }
  if cpu.zf { pc = 0x1113dbf0; continue; }
  pc = 0x1113dbd1; continue;
 }
 0x1113dbd1 => {
  { cpu.sub32(cpu.eax, 0x800u32); }
  if cpu.zf { pc = 0x1113dbe4; continue; }
  pc = 0x1113dbd8; continue;
 }
 0x1113dbd8 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1113dc04; continue; }
  pc = 0x1113dbdc; continue;
 }
 0x1113dbdc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0x3u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113dc04; continue;
 }
 0x1113dbe4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edi; cpu.ecx = v; }
  pc = 0x1113dbfa; continue;
 }
 0x1113dbf0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffffdu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.ebx; cpu.ecx = v; }
  pc = 0x1113dbfa; continue;
 }
 0x1113dbfa => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113dc04; continue;
 }
 0x1113dbfe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0xfffffffcu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113dc04; continue;
 }
 0x1113dc04 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x300u32; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  if cpu.zf { pc = 0x1113dc2f; continue; }
  pc = 0x1113dc0f; continue;
 }
 0x1113dc0f => {
  { cpu.sub32(cpu.eax, 0x200u32); }
  if cpu.zf { pc = 0x1113dc22; continue; }
  pc = 0x1113dc16; continue;
 }
 0x1113dc16 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1113dc3c; continue; }
  pc = 0x1113dc1a; continue;
 }
 0x1113dc1a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0xffffffe3u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113dc3c; continue;
 }
 0x1113dc22 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffe7u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x4u32; cpu.ecx = v; }
  pc = 0x1113dc3a; continue;
 }
 0x1113dc2f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffffebu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x8u32; cpu.ecx = v; }
  pc = 0x1113dc3a; continue;
 }
 0x1113dc3a => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113dc3c; continue;
 }
 0x1113dc3c => {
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
  cpu.push(0x1113dc9a); f_1113e1bf(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1115300cu32); cpu.push(0x1113dcaa); cpu.call(t);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x10u8); }
  if cpu.zf { pc = 0x1113dcb6; continue; }
  pc = 0x1113dcb3; continue;
 }
 0x1113dcb3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffffeu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113dcb6; continue;
 }
 0x1113dcb6 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x8u8); }
  if cpu.zf { pc = 0x1113dcbf; continue; }
  pc = 0x1113dcbc; continue;
 }
 0x1113dcbc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffffbu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113dcbf; continue;
 }
 0x1113dcbf => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x1113dcc8; continue; }
  pc = 0x1113dcc5; continue;
 }
 0x1113dcc5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xfffffff7u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113dcc8; continue;
 }
 0x1113dcc8 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x2u8); }
  if cpu.zf { pc = 0x1113dcd1; continue; }
  pc = 0x1113dcce; continue;
 }
 0x1113dcce => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xffffffefu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113dcd1; continue;
 }
 0x1113dcd1 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1113dcd9; continue; }
  pc = 0x1113dcd6; continue;
 }
 0x1113dcd6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0xffffffdfu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113dcd9; continue;
 }
 0x1113dcd9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = 0xfffff3ffu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113dd0d; continue; }
  pc = 0x1113dce8; continue;
 }
 0x1113dce8 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113dd01; continue; }
  pc = 0x1113dceb; continue;
 }
 0x1113dceb => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113dcf7; continue; }
  pc = 0x1113dcee; continue;
 }
 0x1113dcee => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113dd0f; continue; }
  pc = 0x1113dcf1; continue;
 }
 0x1113dcf1 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)) | 0xcu8; cpu.w8(0x1u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113dd0f; continue;
 }
 0x1113dcf7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xfbu8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x8u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1113dd09; continue;
 }
 0x1113dd01 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xf7u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x4u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1113dd09; continue;
 }
 0x1113dd09 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113dd0f; continue;
 }
 0x1113dd0d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113dd0f; continue;
 }
 0x1113dd0f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113dd2f; continue; }
  pc = 0x1113dd1c; continue;
 }
 0x1113dd1c => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113dd26; continue; }
  pc = 0x1113dd1f; continue;
 }
 0x1113dd1f => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113dd38; continue; }
  pc = 0x1113dd22; continue;
 }
 0x1113dd22 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113dd38; continue;
 }
 0x1113dd26 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x2u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1113dd36; continue;
 }
 0x1113dd2f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x3u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1113dd36; continue;
 }
 0x1113dd36 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113dd38; continue;
 }
 0x1113dd38 => {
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
pub fn f_1113dd42(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113dd42); }
 let mut pc: u32 = 0x1113dd42;
 loop { match pc {
 0x1113dd42 => {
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
  if cpu.zf { pc = 0x1113dd6d; continue; }
  pc = 0x1113dd59; continue;
 }
 0x1113dd59 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1113dd6d; continue; }
  pc = 0x1113dd5e; continue;
 }
 0x1113dd5e => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113dd64); f_1113e1f1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xfffffff7u32; cpu.edi = v; }
  pc = 0x1113df37; continue;
 }
 0x1113dd6d => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x1113dd87; continue; }
  pc = 0x1113dd71; continue;
 }
 0x1113dd71 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x1113dd87; continue; }
  pc = 0x1113dd77; continue;
 }
 0x1113dd77 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x1113dd7e); f_1113e1f1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xfffffffbu32; cpu.edi = v; }
  pc = 0x1113df37; continue;
 }
 0x1113dd87 => {
  { cpu.and8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1113de61; continue; }
  pc = 0x1113dd8f; continue;
 }
 0x1113dd8f => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x1113de61; continue; }
  pc = 0x1113dd99; continue;
 }
 0x1113dd99 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x1113dda0); f_1113e1f1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0xc00u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113de39; continue; }
  pc = 0x1113ddb1; continue;
 }
 0x1113ddb1 => {
  { cpu.sub32(cpu.ecx, 0x400u32); }
  if cpu.zf { pc = 0x1113de11; continue; }
  pc = 0x1113ddb9; continue;
 }
 0x1113ddb9 => {
  { cpu.sub32(cpu.ecx, 0x800u32); }
  if cpu.zf { pc = 0x1113dde9; continue; }
  pc = 0x1113ddc1; continue;
 }
 0x1113ddc1 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x1113de59; continue; }
  pc = 0x1113ddc9; continue;
 }
 0x1113ddc9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153388u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x1118bd18u32); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113dde1; continue; }
  pc = 0x1113dddf; continue;
 }
 0x1113dddf => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1113dde1; continue;
 }
 0x1113dde1 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x1113de57; continue;
 }
 0x1113dde9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153388u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x1113de01; continue; }
  pc = 0x1113ddf9; continue;
 }
 0x1113ddf9 => {
  { let v = cpu.rf64(0x1118bd08u32); cpu.fpush(v); }
  pc = 0x1113de09; continue;
 }
 0x1113de01 => {
  { let v = cpu.rf64(0x1118bd18u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1113de09; continue;
 }
 0x1113de09 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x1113de57; continue;
 }
 0x1113de11 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153388u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x1113de29; continue; }
  pc = 0x1113de21; continue;
 }
 0x1113de21 => {
  { let v = cpu.rf64(0x1118bd18u32); cpu.fpush(v); }
  pc = 0x1113de31; continue;
 }
 0x1113de29 => {
  { let v = cpu.rf64(0x1118bd08u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1113de31; continue;
 }
 0x1113de31 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x1113de57; continue;
 }
 0x1113de39 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153388u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.rf64(0x1118bd08u32); cpu.fpush(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113de51; continue; }
  pc = 0x1113de4f; continue;
 }
 0x1113de4f => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1113de51; continue;
 }
 0x1113de51 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x1113de57; continue;
 }
 0x1113de57 => {
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  pc = 0x1113de59; continue;
 }
 0x1113de59 => {
  { let v: u32 = cpu.edi & 0xfffffffeu32; cpu.edi = v; }
  pc = 0x1113df37; continue;
 }
 0x1113de61 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x1113df37; continue; }
  pc = 0x1113de69; continue;
 }
 0x1113de69 => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x10u8); }
  if cpu.zf { pc = 0x1113df37; continue; }
  pc = 0x1113de73; continue;
 }
 0x1113de73 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x1113de7c; continue; }
  pc = 0x1113de7a; continue;
 }
 0x1113de7a => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x1113de7c; continue;
 }
 0x1113de7c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153388u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.zf { pc = 0x1113df25; continue; }
  pc = 0x1113de96; continue;
 }
 0x1113de96 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1113dea7); f_1113e0f0(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xfffffa00u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xfffffbceu32); }
  if (cpu.sf == cpu.of) { pc = 0x1113dec7; continue; }
  pc = 0x1113debe; continue;
 }
 0x1113debe => {
  { cpu.fpush(0.0); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1113df1b; continue;
 }
 0x1113dec7 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153388u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x1113ded9; continue; }
  pc = 0x1113ded5; continue;
 }
 0x1113ded5 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x1113dedb; continue;
 }
 0x1113ded9 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1113dedb; continue;
 }
 0x1113dedb => {
  { let v: u8 = cpu.r8(0xfffffffau32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) | 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffc03u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1113df0f; continue; }
  pc = 0x1113def0; continue;
 }
 0x1113def0 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  pc = 0x1113def2; continue;
 }
 0x1113def2 => {
  { cpu.and8(cpu.r8(0xfffffff4u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1113defd; continue; }
  pc = 0x1113def7; continue;
 }
 0x1113def7 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1113defd; continue; }
  pc = 0x1113defb; continue;
 }
 0x1113defb => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x1113defd; continue;
 }
 0x1113defd => {
  { let v: u32 = cpu.shr32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xfffffff8u32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1113df09; continue; }
  pc = 0x1113df05; continue;
 }
 0x1113df05 => {
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113df09; continue;
 }
 0x1113df09 => {
  { let v: u32 = cpu.shr32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1113def2; continue; }
  pc = 0x1113df0f; continue;
 }
 0x1113df0f => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1113df1b; continue; }
  pc = 0x1113df13; continue;
 }
 0x1113df13 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1113df1b; continue;
 }
 0x1113df1b => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  pc = 0x1113df27; continue;
 }
 0x1113df25 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x1113df27; continue;
 }
 0x1113df27 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x1113df34; continue; }
  pc = 0x1113df2c; continue;
 }
 0x1113df2c => {
  { let v = 0x10u32; cpu.push(v); }
  cpu.push(0x1113df33); f_1113e1f1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113df34; continue;
 }
 0x1113df34 => {
  { let v: u32 = cpu.edi & 0xfffffffdu32; cpu.edi = v; }
  pc = 0x1113df37; continue;
 }
 0x1113df37 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.ebp)), 0x10u8); }
  if cpu.zf { pc = 0x1113df4e; continue; }
  pc = 0x1113df3d; continue;
 }
 0x1113df3d => {
  { cpu.and8(cpu.r8(0x10u32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x1113df4e; continue; }
  pc = 0x1113df43; continue;
 }
 0x1113df43 => {
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x1113df4a); f_1113e1f1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0xffffffefu32; cpu.edi = v; }
  pc = 0x1113df4e; continue;
 }
 0x1113df4e => {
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
pub fn f_1113df59(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113df59); }
 let mut pc: u32 = 0x1113df59;
 loop { match pc {
 0x1113df59 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113df67); f_1113e009(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113dfc4; continue; }
  pc = 0x1113df6f; continue;
 }
 0x1113df6f => {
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
  cpu.push(0x1113dfa7); f_1113e1ce(cpu);
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113dfb0); f_11142618(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113dfbe; continue; }
  pc = 0x1113dfb7; continue;
 }
 0x1113dfb7 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113dfbd); f_1113dfe1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113dfbe; continue;
 }
 0x1113dfbe => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113dfc4 => {
  { let v = 0xffffu32; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113dfd1); f_1113e1ce(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113dfd9); f_1113dfe1(cpu);
  { let v = cpu.rf64(0x20u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113dfe1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113dfe1); }
 let mut pc: u32 = 0x1113dfe1;
 loop { match pc {
 0x1113dfe1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1113dffd; continue; }
  pc = 0x1113dfea; continue;
 }
 0x1113dfea => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113e008; continue; }
  pc = 0x1113dfec; continue;
 }
 0x1113dfec => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113e008; continue; }
  pc = 0x1113dff1; continue;
 }
 0x1113dff1 => {
  cpu.push(0x1113dff6); f_11142606(cpu);
  { let v: u32 = 0x22u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113dffd => {
  cpu.push(0x1113e002); f_11142606(cpu);
  { let v: u32 = 0x21u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113e008; continue;
 }
 0x1113e008 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e009(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e009); }
 let mut pc: u32 = 0x1113e009;
 loop { match pc {
 0x1113e009 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x1118bc30u32; cpu.eax = v; }
  pc = 0x1113e010; continue;
 }
 0x1113e010 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x4u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x1113e026; continue; }
  pc = 0x1113e018; continue;
 }
 0x1113e018 => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x1118bd08u32); }
  if (cpu.sf != cpu.of) { pc = 0x1113e010; continue; }
  pc = 0x1113e023; continue;
 }
 0x1113e023 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e026 => {
  { let v: u32 = cpu.r32(0x1118bc34u32.wrapping_add(cpu.ecx.wrapping_mul(8))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e02e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e02e); }
 let mut pc: u32 = 0x1113e02e;
 loop { match pc {
 0x1113e02e => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x1113e03a; continue; }
  pc = 0x1113e036; continue;
 }
 0x1113e036 => {
  { let v = 0x5u32; cpu.push(v); }
  pc = 0x1113e050; continue;
 }
 0x1113e03a => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x1113e042; continue; }
  pc = 0x1113e03e; continue;
 }
 0x1113e03e => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x1113e050; continue;
 }
 0x1113e042 => {
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x1113e04a; continue; }
  pc = 0x1113e046; continue;
 }
 0x1113e046 => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x1113e050; continue;
 }
 0x1113e04a => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1113e052; continue; }
  pc = 0x1113e04e; continue;
 }
 0x1113e04e => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x1113e050; continue;
 }
 0x1113e050 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e052 => {
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e05b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e05b); }
 let mut pc: u32 = 0x1113e05b;
 loop { match pc {
 0x1113e05b => {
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
pub fn f_1113e06d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e06d); }
 let mut pc: u32 = 0x1113e06d;
 loop { match pc {
 0x1113e06d => {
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
pub fn f_1113e096(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e096); }
 let mut pc: u32 = 0x1113e096;
 loop { match pc {
 0x1113e096 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x7ff00000u32); }
  if !cpu.zf { pc = 0x1113e0ad; continue; }
  pc = 0x1113e0a4; continue;
 }
 0x1113e0a4 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x1113e0bf; continue; }
  pc = 0x1113e0a9; continue;
 }
 0x1113e0a9 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x1113e0e9; continue;
 }
 0x1113e0ad => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xfff00000u32); }
  if !cpu.zf { pc = 0x1113e0bf; continue; }
  pc = 0x1113e0b6; continue;
 }
 0x1113e0b6 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if !cpu.zf { pc = 0x1113e0bf; continue; }
  pc = 0x1113e0bb; continue;
 }
 0x1113e0bb => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x1113e0e9; continue;
 }
 0x1113e0bf => {
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x7ff8u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.eax; cpu.ecx = v; }
  { cpu.sub16((cpu.ecx as u16), (cpu.eax as u16)); }
  if !cpu.zf { pc = 0x1113e0d2; continue; }
  pc = 0x1113e0ce; continue;
 }
 0x1113e0ce => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x1113e0e9; continue;
 }
 0x1113e0d2 => {
  { cpu.sub16((cpu.ecx as u16), 0x7ff0u16); }
  if !cpu.zf { pc = 0x1113e0ec; continue; }
  pc = 0x1113e0d9; continue;
 }
 0x1113e0d9 => {
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x7ffffu32); }
  if !cpu.zf { pc = 0x1113e0e7; continue; }
  pc = 0x1113e0e2; continue;
 }
 0x1113e0e2 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edx); }
  if cpu.zf { pc = 0x1113e0ec; continue; }
  pc = 0x1113e0e7; continue;
 }
 0x1113e0e7 => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x1113e0e9; continue;
 }
 0x1113e0e9 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e0ec => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e0f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e0f0); }
 let mut pc: u32 = 0x1113e0f0;
 loop { match pc {
 0x1113e0f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153388u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x1113e110; continue; }
  pc = 0x1113e104; continue;
 }
 0x1113e104 => {
  { cpu.fpush(0.0); }
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1113e1a6; continue;
 }
 0x1113e110 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.and16(cpu.r16(0xeu32.wrapping_add(cpu.ebp)), 0x7ff0u16); }
  if !cpu.zf { pc = 0x1113e17f; continue; }
  pc = 0x1113e11a; continue;
 }
 0x1113e11a => {
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xfffffu32); }
  if !cpu.zf { pc = 0x1113e128; continue; }
  pc = 0x1113e123; continue;
 }
 0x1113e123 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x1113e17f; continue; }
  pc = 0x1113e128; continue;
 }
 0x1113e128 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11153388u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = 0xfffffc03u32; cpu.esi = v; }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x1113e140; continue; }
  pc = 0x1113e13b; continue;
 }
 0x1113e13b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1113e142; continue;
 }
 0x1113e140 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1113e142; continue;
 }
 0x1113e142 => {
  { cpu.and8(cpu.r8(0xeu32.wrapping_add(cpu.ebp)), 0x10u8); }
  if !cpu.zf { pc = 0x1113e15b; continue; }
  pc = 0x1113e148; continue;
 }
 0x1113e148 => {
  { let v: u32 = cpu.shl32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x1113e155; continue; }
  pc = 0x1113e151; continue;
 }
 0x1113e151 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)) | 0x1u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113e155; continue;
 }
 0x1113e155 => {
  { let v: u32 = cpu.shl32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 1u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x1113e142; continue;
 }
 0x1113e15b => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)) & 0xffefu16; cpu.w16(0xeu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1113e169; continue; }
  pc = 0x1113e165; continue;
 }
 0x1113e165 => {
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113e169; continue;
 }
 0x1113e169 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1113e177); f_1113e06d(cpu);
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1113e1a6; continue;
 }
 0x1113e17f => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1113e18d); f_1113e06d(cpu);
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.shr32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16) & 0x7ffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0x3feu32); cpu.esi = v; }
  pc = 0x1113e1a6; continue;
 }
 0x1113e1a6 => {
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
pub fn f_1113e1b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e1b1); }
 let mut pc: u32 = 0x1113e1b1;
 loop { match pc {
 0x1113e1b1 => {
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
pub fn f_1113e1bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e1bf); }
 let mut pc: u32 = 0x1113e1bf;
 loop { match pc {
 0x1113e1bf => {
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
pub fn f_1113e1ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e1ce); }
 let mut pc: u32 = 0x1113e1ce;
 loop { match pc {
 0x1113e1ce => {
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
pub fn f_1113e1f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e1f1); }
 let mut pc: u32 = 0x1113e1f1;
 loop { match pc {
 0x1113e1f1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1113e208; continue; }
  pc = 0x1113e1fe; continue;
 }
 0x1113e1fe => {
  { let v = cpu.rf80(0x1118bd30u32); cpu.fpush(v); }
  { let v = cpu.fi32(cpu.st(0)); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x1113e208; continue;
 }
 0x1113e208 => {
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1113e21d; continue; }
  pc = 0x1113e20d; continue;
 }
 0x1113e20d => {
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = cpu.rf80(0x1118bd30u32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  pc = 0x1113e21d; continue;
 }
 0x1113e21d => {
  { cpu.and8((cpu.ecx as u8), 0x10u8); }
  if cpu.zf { pc = 0x1113e22c; continue; }
  pc = 0x1113e222; continue;
 }
 0x1113e222 => {
  { let v = cpu.rf80(0x1118bd3cu32); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x1113e22c; continue;
 }
 0x1113e22c => {
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1113e23a; continue; }
  pc = 0x1113e231; continue;
 }
 0x1113e231 => {
  { cpu.fpush(0.0); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  {  }
  pc = 0x1113e23a; continue;
 }
 0x1113e23a => {
  { cpu.and8((cpu.ecx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1113e245; continue; }
  pc = 0x1113e23f; continue;
 }
 0x1113e23f => {
  { cpu.fpush(std::f64::consts::PI); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  {  }
  pc = 0x1113e245; continue;
 }
 0x1113e245 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e247(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e247); }
 let mut pc: u32 = 0x1113e247;
 loop { match pc {
 0x1113e247 => {
  { let v: u32 = cpu.r32(0x112cf920u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x14u32; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x1113e25b; continue; }
  pc = 0x1113e254; continue;
 }
 0x1113e254 => {
  { let v: u32 = 0x200u32; cpu.eax = v; }
  pc = 0x1113e261; continue;
 }
 0x1113e25b => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1113e266; continue; }
  pc = 0x1113e25f; continue;
 }
 0x1113e25f => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1113e261; continue;
 }
 0x1113e261 => {
  { let v: u32 = cpu.eax; cpu.w32(0x112cf920u32, v); }
  pc = 0x1113e266; continue;
 }
 0x1113e266 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113e26e); f_11140f35(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce908u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113e29a; continue; }
  pc = 0x1113e279; continue;
 }
 0x1113e279 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x112cf920u32, v); }
  cpu.push(0x1113e287); f_11140f35(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce908u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113e29a; continue; }
  pc = 0x1113e292; continue;
 }
 0x1113e292 => {
  { let v = 0x1au32; cpu.push(v); }
  cpu.push(0x1113e299); f_1113b10c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113e29a; continue;
 }
 0x1113e29a => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x1118bd48u32; cpu.eax = v; }
  pc = 0x1113e2a1; continue;
 }
 0x1113e2a1 => {
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x1118bfc8u32); }
  if (cpu.sf != cpu.of) { pc = 0x1113e2a1; continue; }
  pc = 0x1113e2b7; continue;
 }
 0x1113e2b7 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x1118bd58u32; cpu.edx = v; }
  pc = 0x1113e2be; continue;
 }
 0x1113e2be => {
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 5u32); cpu.esi = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1113e2de; continue; }
  pc = 0x1113e2da; continue;
 }
 0x1113e2da => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113e2e1; continue; }
  pc = 0x1113e2de; continue;
 }
 0x1113e2de => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1113e2e1; continue;
 }
 0x1113e2e1 => {
  { let v: u32 = cpu.edx.wrapping_add(0x20u32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0x1118bdb8u32); }
  if (cpu.sf != cpu.of) { pc = 0x1113e2be; continue; }
  pc = 0x1113e2ed; continue;
 }
 0x1113e2ed => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e2ef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e2ef); }
 let mut pc: u32 = 0x1113e2ef;
 loop { match pc {
 0x1113e2ef => {
  cpu.push(0x1113e2f4); f_1113e5f3(cpu);
  { cpu.sub8(cpu.r8(0x112cdd7cu32), 0x0u8); }
  if cpu.zf { pc = 0x1113e302; continue; }
  pc = 0x1113e2fd; continue;
 }
 0x1113e2fd => {
  pc = 0x1114261b; continue;
 }
 0x1113e302 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1114261b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  cpu.push(0x11142626); f_1113ea39(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x112cf920u32), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1114268f; continue; }
  pc = 0x11142632; continue;
 }
 0x11142632 => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x11142633; continue;
 }
 0x11142633 => {
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11142685; continue; }
  pc = 0x11142644; continue;
 }
 0x11142644 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x11142657; continue; }
  pc = 0x1114264a; continue;
 }
 0x1114264a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11142650); f_1113a28c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x11142657; continue; }
  pc = 0x11142656; continue;
 }
 0x11142656 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11142657; continue;
 }
 0x11142657 => {
  { cpu.sub32(cpu.edi, 0x14u32); }
  if (cpu.sf != cpu.of) { pc = 0x11142685; continue; }
  pc = 0x1114265c; continue;
 }
 0x1114265c => {
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153074u32); cpu.push(0x1114266e); cpu.call(t);
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.push(v); }
  cpu.push(0x1114267b); f_1113a3d9(cpu);
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x11142685; continue;
 }
 0x11142685 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x112cf920u32)); }
  if (cpu.sf != cpu.of) { pc = 0x11142633; continue; }
  pc = 0x1114268e; continue;
 }
 0x1114268e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1114268f; continue;
 }
 0x1114268f => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x11142696); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e303(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e303); }
 let mut pc: u32 = 0x1113e303;
 loop { match pc {
 0x1113e303 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1118bd48u32; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x1113e327; continue; }
  pc = 0x1113e310; continue;
 }
 0x1113e310 => {
  { cpu.sub32(cpu.eax, 0x1118bfa8u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113e327; continue; }
  pc = 0x1113e317; continue;
 }
 0x1113e317 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113e325); f_1113ea39(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e327 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153058u32); cpu.push(0x1113e331); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e332(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e332); }
 let mut pc: u32 = 0x1113e332;
 loop { match pc {
 0x1113e332 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (cpu.sf == cpu.of) { pc = 0x1113e346; continue; }
  pc = 0x1113e33b; continue;
 }
 0x1113e33b => {
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113e344); f_1113ea39(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e346 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153058u32); cpu.push(0x1113e354); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e355(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e355); }
 let mut pc: u32 = 0x1113e355;
 loop { match pc {
 0x1113e355 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1118bd48u32; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x1113e379; continue; }
  pc = 0x1113e362; continue;
 }
 0x1113e362 => {
  { cpu.sub32(cpu.eax, 0x1118bfa8u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113e379; continue; }
  pc = 0x1113e369; continue;
 }
 0x1113e369 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113e377); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e379 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1115305cu32); cpu.push(0x1113e383); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e384(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e384); }
 let mut pc: u32 = 0x1113e384;
 loop { match pc {
 0x1113e384 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x14u32); }
  if (cpu.sf == cpu.of) { pc = 0x1113e398; continue; }
  pc = 0x1113e38d; continue;
 }
 0x1113e38d => {
  { let v: u32 = cpu.add32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113e396); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e398 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1115305cu32); cpu.push(0x1113e3a6); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e3a7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e3a7); }
 let mut pc: u32 = 0x1113e3a7;
 loop { match pc {
 0x1113e3a7 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1113e3b4); f_111412e5(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113e430; continue; }
  pc = 0x1113e3b9; continue;
 }
 0x1113e3b9 => {
  { cpu.sub32(cpu.esi, 0x1118bd68u32); }
  if !cpu.zf { pc = 0x1113e3c5; continue; }
  pc = 0x1113e3c1; continue;
 }
 0x1113e3c1 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1113e3d0; continue;
 }
 0x1113e3c5 => {
  { cpu.sub32(cpu.esi, 0x1118bd88u32); }
  if !cpu.zf { pc = 0x1113e430; continue; }
  pc = 0x1113e3cd; continue;
 }
 0x1113e3cd => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1113e3d0; continue;
 }
 0x1113e3d0 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x112cdd88u32)); cpu.w32(0x112cdd88u32, v); }
  { cpu.and16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x10cu16); }
  if !cpu.zf { pc = 0x1113e430; continue; }
  pc = 0x1113e3de; continue;
 }
 0x1113e3de => {
  { cpu.sub32(cpu.r32(0x112cdd8cu32.wrapping_add(cpu.eax.wrapping_mul(4))), 0x0u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x112cdd8cu32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0x1000u32; cpu.ebx = v; }
  if !cpu.zf { pc = 0x1113e416; continue; }
  pc = 0x1113e3f6; continue;
 }
 0x1113e3f6 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113e3fc); f_1113a34d(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if !cpu.zf { pc = 0x1113e416; continue; }
  pc = 0x1113e403; continue;
 }
 0x1113e403 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113e423; continue;
 }
 0x1113e416 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113e423; continue;
 }
 0x1113e423 => {
  { let v: u16 = cpu.or16(cpu.r16(0xcu32.wrapping_add(cpu.esi)), 0x1102u16); cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e430 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e434(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e434); }
 let mut pc: u32 = 0x1113e434;
 loop { match pc {
 0x1113e434 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0x0u32); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x1113e45c; continue; }
  pc = 0x1113e43c; continue;
 }
 0x1113e43c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.esi)), 0x10u8); }
  if cpu.zf { pc = 0x1113e45c; continue; }
  pc = 0x1113e446; continue;
 }
 0x1113e446 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e44c); f_1113e597(cpu);
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.esi)) & 0xeeu8; cpu.w8(0xdu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113e45c; continue;
 }
 0x1113e45c => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e45e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e45e); }
 let mut pc: u32 = 0x1113e45e;
 loop { match pc {
 0x1113e45e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x112ce8e0u32)); }
  if !cpu.cf { pc = 0x1113e4a3; continue; }
  pc = 0x1113e46b; continue;
 }
 0x1113e46b => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x1113e4a3; continue; }
  pc = 0x1113e486; continue;
 }
 0x1113e486 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e48d); f_111428fc(cpu);
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e493); f_1113e4bb(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x1113e49b); f_1114295b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e4a3 => {
  cpu.push(0x1113e4a8); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1113e4b3); f_1114260f(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e4bb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e4bb); }
 let mut pc: u32 = 0x1113e4bb;
 loop { match pc {
 0x1113e4bb => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e4c7); f_111428ba(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113e509; continue; }
  pc = 0x1113e4cd; continue;
 }
 0x1113e4cd => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x1113e4d7; continue; }
  pc = 0x1113e4d2; continue;
 }
 0x1113e4d2 => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if !cpu.zf { pc = 0x1113e4ed; continue; }
  pc = 0x1113e4d7; continue;
 }
 0x1113e4d7 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1113e4de); f_111428ba(cpu);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x1113e4e7); f_111428ba(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113e509; continue; }
  pc = 0x1113e4ed; continue;
 }
 0x1113e4ed => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e4f3); f_111428ba(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153060u32); cpu.push(0x1113e4fb); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113e509; continue; }
  pc = 0x1113e4ff; continue;
 }
 0x1113e4ff => {
  let t = cpu.r32(0x1115304cu32); cpu.push(0x1113e505); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1113e50b; continue;
 }
 0x1113e509 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1113e50b; continue;
 }
 0x1113e50b => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e511); f_1114283b(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1113e539; continue; }
  pc = 0x1113e52d; continue;
 }
 0x1113e52d => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1113e533); f_11142593(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1113e53b; continue;
 }
 0x1113e539 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113e53b; continue;
 }
 0x1113e53b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e53e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e53e); }
 let mut pc: u32 = 0x1113e53e;
 loop { match pc {
 0x1113e53e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x83u8); }
  if cpu.zf { pc = 0x1113e567; continue; }
  pc = 0x1113e54a; continue;
 }
 0x1113e54a => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x1113e567; continue; }
  pc = 0x1113e54e; continue;
 }
 0x1113e54e => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1113e556); f_1113a3d9(cpu);
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.esi)) & 0xfbf7u16; cpu.w16(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113e567; continue;
 }
 0x1113e567 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e569(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e569); }
 let mut pc: u32 = 0x1113e569;
 loop { match pc {
 0x1113e569 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e574); f_1113e597(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113e57e; continue; }
  pc = 0x1113e579; continue;
 }
 0x1113e579 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e57e => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x1113e593; continue; }
  pc = 0x1113e584; continue;
 }
 0x1113e584 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1113e58c); f_1114297d(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e593 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e597(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e597); }
 let mut pc: u32 = 0x1113e597;
 loop { match pc {
 0x1113e597 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x1113e5e4; continue; }
  pc = 0x1113e5ad; continue;
 }
 0x1113e5ad => {
  { cpu.and16((cpu.eax as u16), 0x108u16); }
  if cpu.zf { pc = 0x1113e5e4; continue; }
  pc = 0x1113e5b3; continue;
 }
 0x1113e5b3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113e5e4; continue; }
  pc = 0x1113e5be; continue;
 }
 0x1113e5be => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1113e5c8); f_111410b1(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x1113e5dd; continue; }
  pc = 0x1113e5cf; continue;
 }
 0x1113e5cf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x1113e5e4; continue; }
  pc = 0x1113e5d6; continue;
 }
 0x1113e5d6 => {
  { let v: u8 = (cpu.eax as u8) & 0xfdu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x1113e5e4; continue;
 }
 0x1113e5dd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | 0x20u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  pc = 0x1113e5e4; continue;
 }
 0x1113e5e4 => {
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
pub fn f_1113e5f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e5f3); }
 let mut pc: u32 = 0x1113e5f3;
 loop { match pc {
 0x1113e5f3 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1113e5fa); f_1113e5fc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e5fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e5fc); }
 let mut pc: u32 = 0x1113e5fc;
 loop { match pc {
 0x1113e5fc => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x1113e60a); f_1113ea39(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x112cf920u32), cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113e689; continue; }
  pc = 0x1113e615; continue;
 }
 0x1113e615 => {
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113e680; continue; }
  pc = 0x1113e621; continue;
 }
 0x1113e621 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x1113e680; continue; }
  pc = 0x1113e627; continue;
 }
 0x1113e627 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e62e); f_1113e332(cpu);
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x83u8); }
  if cpu.zf { pc = 0x1113e670; continue; }
  pc = 0x1113e640; continue;
 }
 0x1113e640 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), 0x1u32); }
  if !cpu.zf { pc = 0x1113e656; continue; }
  pc = 0x1113e647; continue;
 }
 0x1113e647 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113e64d); f_1113e569(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113e670; continue; }
  pc = 0x1113e653; continue;
 }
 0x1113e653 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1113e670; continue;
 }
 0x1113e656 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x1113e670; continue; }
  pc = 0x1113e65d; continue;
 }
 0x1113e65d => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1113e670; continue; }
  pc = 0x1113e662; continue;
 }
 0x1113e662 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113e668); f_1113e569(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113e670; continue; }
  pc = 0x1113e66e; continue;
 }
 0x1113e66e => {
  { let v: u32 = cpu.edi | cpu.eax; cpu.edi = v; }
  pc = 0x1113e670; continue;
 }
 0x1113e670 => {
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e67e); f_1113e384(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113e680; continue;
 }
 0x1113e680 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x112cf920u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1113e615; continue; }
  pc = 0x1113e689; continue;
 }
 0x1113e689 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1113e690); f_1113ea9a(cpu);
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x1u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if cpu.zf { pc = 0x1113e69c; continue; }
  pc = 0x1113e69a; continue;
 }
 0x1113e69a => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1113e69c; continue;
 }
 0x1113e69c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e6a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e6a0); }
 let mut pc: u32 = 0x1113e6a0;
 loop { match pc {
 0x1113e6a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x112cdf44u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x61u8); }
  if cpu.zf { pc = 0x1113e6d9; continue; }
  pc = 0x1113e6bf; continue;
 }
 0x1113e6bf => {
  { cpu.sub8((cpu.eax as u8), 0x72u8); }
  if cpu.zf { pc = 0x1113e6d2; continue; }
  pc = 0x1113e6c3; continue;
 }
 0x1113e6c3 => {
  { cpu.sub8((cpu.eax as u8), 0x77u8); }
  if !cpu.zf { pc = 0x1113e7ed; continue; }
  pc = 0x1113e6cb; continue;
 }
 0x1113e6cb => {
  { let v: u32 = 0x301u32; cpu.ecx = v; }
  pc = 0x1113e6de; continue;
 }
 0x1113e6d2 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi | 0x1u32; cpu.esi = v; }
  pc = 0x1113e6e1; continue;
 }
 0x1113e6d9 => {
  { let v: u32 = 0x109u32; cpu.ecx = v; }
  pc = 0x1113e6de; continue;
 }
 0x1113e6de => {
  { let v: u32 = cpu.esi | 0x2u32; cpu.esi = v; }
  pc = 0x1113e6e1; continue;
 }
 0x1113e6e1 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x1113e6e4; continue;
 }
 0x1113e6e4 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1113e7d3; continue; }
  pc = 0x1113e6f0; continue;
 }
 0x1113e6f0 => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if cpu.zf { pc = 0x1113e7d3; continue; }
  pc = 0x1113e6f8; continue;
 }
 0x1113e6f8 => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x54u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113e772; continue; }
  pc = 0x1113e700; continue;
 }
 0x1113e700 => {
  if cpu.zf { pc = 0x1113e762; continue; }
  pc = 0x1113e702; continue;
 }
 0x1113e702 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113e74c; continue; }
  pc = 0x1113e707; continue;
 }
 0x1113e707 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x19u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113e742; continue; }
  pc = 0x1113e70c; continue;
 }
 0x1113e70c => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xeu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113e72d; continue; }
  pc = 0x1113e711; continue;
 }
 0x1113e711 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1113e7c4; continue; }
  pc = 0x1113e718; continue;
 }
 0x1113e718 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x1113e7c4; continue; }
  pc = 0x1113e721; continue;
 }
 0x1113e721 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx | 0x20u32; cpu.ecx = v; }
  pc = 0x1113e6e4; continue;
 }
 0x1113e72d => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x1113e7c4; continue; }
  pc = 0x1113e736; continue;
 }
 0x1113e736 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx | 0x10u32; cpu.ecx = v; }
  pc = 0x1113e6e4; continue;
 }
 0x1113e742 => {
  { cpu.and8((cpu.ecx as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1113e7c4; continue; }
  pc = 0x1113e747; continue;
 }
 0x1113e747 => {
  { let v: u32 = cpu.ecx | 0x40u32; cpu.ecx = v; }
  pc = 0x1113e6e4; continue;
 }
 0x1113e74c => {
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x1113e7c4; continue; }
  pc = 0x1113e751; continue;
 }
 0x1113e751 => {
  { let v: u32 = cpu.ecx & 0xfffffffeu32; cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0xfffffffcu32; cpu.esi = v; }
  { let v: u32 = cpu.ecx | 0x2u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi | 0x80u32; cpu.esi = v; }
  pc = 0x1113e6e4; continue;
 }
 0x1113e762 => {
  { let v: u32 = 0x1000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1113e7c4; continue; }
  pc = 0x1113e76b; continue;
 }
 0x1113e76b => {
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  pc = 0x1113e6e4; continue;
 }
 0x1113e772 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x62u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113e7bf; continue; }
  pc = 0x1113e777; continue;
 }
 0x1113e777 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x1113e7a8; continue; }
  pc = 0x1113e77a; continue;
 }
 0x1113e77a => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xbu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1113e791; continue; }
  pc = 0x1113e77f; continue;
 }
 0x1113e77f => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x6u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1113e7c4; continue; }
  pc = 0x1113e784; continue;
 }
 0x1113e784 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0xc0u8); }
  if !cpu.zf { pc = 0x1113e7c4; continue; }
  pc = 0x1113e789; continue;
 }
 0x1113e789 => {
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x40u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1113e6e4; continue;
 }
 0x1113e791 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x1113e7c4; continue; }
  pc = 0x1113e796; continue;
 }
 0x1113e796 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi & 0xffffbfffu32; cpu.esi = v; }
  pc = 0x1113e6e4; continue;
 }
 0x1113e7a8 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x1113e7c4; continue; }
  pc = 0x1113e7ad; continue;
 }
 0x1113e7ad => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi | 0x4000u32; cpu.esi = v; }
  pc = 0x1113e6e4; continue;
 }
 0x1113e7bf => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0xc0u8); }
  if cpu.zf { pc = 0x1113e7cb; continue; }
  pc = 0x1113e7c4; continue;
 }
 0x1113e7c4 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1113e6e4; continue;
 }
 0x1113e7cb => {
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x80u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1113e6e4; continue;
 }
 0x1113e7d3 => {
  { let v = 0x1a4u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113e7e4); f_11142a10(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x1113e7f1; continue; }
  pc = 0x1113e7ed; continue;
 }
 0x1113e7ed => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113e80b; continue;
 }
 0x1113e7f1 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x112cdd88u32)); cpu.w32(0x112cdd88u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113e80b; continue;
 }
 0x1113e80b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e810); }
 let mut pc: u32 = 0x1113e810;
 loop { match pc {
 0x1113e810 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  cpu.push(0x1113e81e); f_1113ea39(cpu);
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x112cf920u32), cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113e8ca; continue; }
  pc = 0x1113e82d; continue;
 }
 0x1113e82d => {
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1113e870; continue; }
  pc = 0x1113e839; continue;
 }
 0x1113e839 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if !cpu.zf { pc = 0x1113e860; continue; }
  pc = 0x1113e83f; continue;
 }
 0x1113e83f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e846); f_1113e332(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x83u8); }
  if cpu.zf { pc = 0x1113e86b; continue; }
  pc = 0x1113e857; continue;
 }
 0x1113e857 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1113e85e); f_1113e384(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113e860; continue;
 }
 0x1113e860 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x112cf920u32)); }
  if (cpu.sf != cpu.of) { pc = 0x1113e82d; continue; }
  pc = 0x1113e869; continue;
 }
 0x1113e869 => {
  pc = 0x1113e8ca; continue;
 }
 0x1113e86b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x1113e8b4; continue;
 }
 0x1113e870 => {
  { let v = 0x38u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  cpu.push(0x1113e87a); f_1113a34d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x1113e8ca; continue; }
  pc = 0x1113e890; continue;
 }
 0x1113e890 => {
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153064u32); cpu.push(0x1113e89a); cpu.call(t);
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x20u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153058u32); cpu.push(0x1113e8ac); cpu.call(t);
  { let v: u32 = cpu.r32(0x112ce908u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edi = v; }
  pc = 0x1113e8b4; continue;
 }
 0x1113e8b4 => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x1113e8ca; continue; }
  pc = 0x1113e8b8; continue;
 }
 0x1113e8b8 => {
  { let v: u32 = cpu.or32(cpu.r32(0x10u32.wrapping_add(cpu.edi)), 0xffffffffu32); cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.edi), v); }
  pc = 0x1113e8ca; continue;
 }
 0x1113e8ca => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x1113e8d1); f_1113ea9a(cpu);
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
pub fn f_1113e8d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e8d8); }
 let mut pc: u32 = 0x1113e8d8;
 loop { match pc {
 0x1113e8d8 => {
  { let v: u32 = cpu.r32(0x112cdd98u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113e8f0; continue; }
  pc = 0x1113e8e1; continue;
 }
 0x1113e8e1 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.eax; cpu.push(0x1113e8e7); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113e8f0; continue; }
  pc = 0x1113e8ec; continue;
 }
 0x1113e8ec => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e8f0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e8f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e8f3); }
 let mut pc: u32 = 0x1113e8f3;
 loop { match pc {
 0x1113e8f3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), cpu.eax); }
  { let v = 0x1000u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1115306cu32); cpu.push(0x1113e90a); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce904u32, v); }
  if cpu.zf { pc = 0x1113e928; continue; }
  pc = 0x1113e913; continue;
 }
 0x1113e913 => {
  cpu.push(0x1113e918); f_1113eaaf(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113e92b; continue; }
  pc = 0x1113e91c; continue;
 }
 0x1113e91c => {
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.r32(0x11153068u32); cpu.push(0x1113e928); cpu.call(t);
  pc = 0x1113e928; continue;
 }
 0x1113e928 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113e92b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e92f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e92f); }
 let mut pc: u32 = 0x1113e92f;
 loop { match pc {
 0x1113e92f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x112ce8fcu32), cpu.ebx); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11153008u32); cpu.ebp = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113e985; continue; }
  pc = 0x1113e941; continue;
 }
 0x1113e941 => {
  { let v: u32 = cpu.r32(0x112ce900u32); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11153070u32); cpu.edi = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax); cpu.esi = v; }
  pc = 0x1113e951; continue;
 }
 0x1113e951 => {
  { let v = 0x4000u32; cpu.push(v); }
  { let v = 0x100000u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1113e95f); cpu.call(t);
  { let v = 0x8000u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1113e96a); cpu.call(t);
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1113e977); cpu.call(t);
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x112ce8fcu32)); }
  if (cpu.sf != cpu.of) { pc = 0x1113e951; continue; }
  pc = 0x1113e983; continue;
 }
 0x1113e983 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113e985; continue;
 }
 0x1113e985 => {
  { let v = cpu.r32(0x112ce900u32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.ebp; cpu.push(0x1113e995); cpu.call(t);
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.r32(0x11153068u32); cpu.push(0x1113e9a1); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e9a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e9a4); }
 let mut pc: u32 = 0x1113e9a4;
 loop { match pc {
 0x1113e9a4 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11153064u32); cpu.esi = v; }
  { let v = cpu.r32(0x1118c010u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1113e9b3); cpu.call(t);
  { let v = cpu.r32(0x1118c000u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1113e9bb); cpu.call(t);
  { let v = cpu.r32(0x1118bff0u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1113e9c3); cpu.call(t);
  { let v = cpu.r32(0x1118bfd0u32); cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1113e9cb); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113e9cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113e9cd); }
 let mut pc: u32 = 0x1113e9cd;
 loop { match pc {
 0x1113e9cd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11153074u32); cpu.edi = v; }
  { let v: u32 = 0x1118bfccu32; cpu.esi = v; }
  pc = 0x1113e9da; continue;
 }
 0x1113e9da => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113ea0b; continue; }
  pc = 0x1113e9e0; continue;
 }
 0x1113e9e0 => {
  { cpu.sub32(cpu.esi, 0x1118c010u32); }
  if cpu.zf { pc = 0x1113ea0b; continue; }
  pc = 0x1113e9e8; continue;
 }
 0x1113e9e8 => {
  { cpu.sub32(cpu.esi, 0x1118c000u32); }
  if cpu.zf { pc = 0x1113ea0b; continue; }
  pc = 0x1113e9f0; continue;
 }
 0x1113e9f0 => {
  { cpu.sub32(cpu.esi, 0x1118bff0u32); }
  if cpu.zf { pc = 0x1113ea0b; continue; }
  pc = 0x1113e9f8; continue;
 }
 0x1113e9f8 => {
  { cpu.sub32(cpu.esi, 0x1118bfd0u32); }
  if cpu.zf { pc = 0x1113ea0b; continue; }
  pc = 0x1113ea00; continue;
 }
 0x1113ea00 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1113ea03); cpu.call(t);
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x1113ea0a); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113ea0b; continue;
 }
 0x1113ea0b => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1118c08cu32); }
  if (cpu.sf != cpu.of) { pc = 0x1113e9da; continue; }
  pc = 0x1113ea16; continue;
 }
 0x1113ea16 => {
  { let v = cpu.r32(0x1118bff0u32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1113ea1e); cpu.call(t);
  { let v = cpu.r32(0x1118c000u32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1113ea26); cpu.call(t);
  { let v = cpu.r32(0x1118c010u32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1113ea2e); cpu.call(t);
  { let v = cpu.r32(0x1118bfd0u32); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1113ea36); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113ea39(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113ea39); }
 let mut pc: u32 = 0x1113ea39;
 loop { match pc {
 0x1113ea39 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x1118bfccu32.wrapping_add(cpu.eax.wrapping_mul(4))), 0x0u32); }
  { let v: u32 = 0x1118bfccu32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if !cpu.zf { pc = 0x1113ea8f; continue; }
  pc = 0x1113ea51; continue;
 }
 0x1113ea51 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x18u32; cpu.push(v); }
  cpu.push(0x1113ea59); f_1113a34d(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1113ea68; continue; }
  pc = 0x1113ea60; continue;
 }
 0x1113ea60 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x1113ea67); f_1113b10c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113ea68; continue;
 }
 0x1113ea68 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x1113ea6f); f_1113ea39(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1113ea80; continue; }
  pc = 0x1113ea76; continue;
 }
 0x1113ea76 => {
  let t = cpu.r32(0x11153064u32); cpu.push(0x1113ea7c); cpu.call(t);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x1113ea86; continue;
 }
 0x1113ea80 => {
  cpu.push(0x1113ea85); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1113ea86; continue;
 }
 0x1113ea86 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x1113ea8d); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1113ea8f; continue;
 }
 0x1113ea8f => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  let t = cpu.r32(0x11153058u32); cpu.push(0x1113ea97); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113ea9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113ea9a); }
 let mut pc: u32 = 0x1113ea9a;
 loop { match pc {
 0x1113ea9a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x1118bfccu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.push(v); }
  let t = cpu.r32(0x1115305cu32); cpu.push(0x1113eaad); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113eaaf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113eaaf); }
 let mut pc: u32 = 0x1113eaaf;
 loop { match pc {
 0x1113eaaf => {
  { let v = 0x140u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.r32(0x11153004u32); cpu.push(0x1113eac2); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce900u32, v); }
  if !cpu.zf { pc = 0x1113eacc; continue; }
  pc = 0x1113eacb; continue;
 }
 0x1113eacb => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113eacc => {
  { let v: u32 = cpu.r32(0x112ce8f8u32) & 0x0u32; cpu.w32(0x112ce8f8u32, v); }
  { let v: u32 = cpu.and32(cpu.r32(0x112ce8fcu32), 0x0u32); cpu.w32(0x112ce8fcu32, v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce8f4u32, v); }
  { let v: u32 = 0x10u32; cpu.w32(0x112ce8ecu32, v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113eaed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113eaed); }
 let mut pc: u32 = 0x1113eaed;
 loop { match pc {
 0x1113eaed => {
  { let v: u32 = cpu.r32(0x112ce8fcu32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x112ce900u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  pc = 0x1113eafd; continue;
 }
 0x1113eafd => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1113eb15; continue; }
  pc = 0x1113eb01; continue;
 }
 0x1113eb01 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x100000u32); }
  if cpu.cf { pc = 0x1113eb17; continue; }
  pc = 0x1113eb10; continue;
 }
 0x1113eb10 => {
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  pc = 0x1113eafd; continue;
 }
 0x1113eb15 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113eb17; continue;
 }
 0x1113eb17 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113eb18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113eb18); }
 let mut pc: u32 = 0x1113eb18;
 loop { match pc {
 0x1113eb18 => {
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
  if !cpu.zf { pc = 0x1113ebde; continue; }
  pc = 0x1113eb5f; continue;
 }
 0x1113eb5f => {
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x1113eb70; continue; }
  pc = 0x1113eb6d; continue;
 }
 0x1113eb6d => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113eb70; continue;
 }
 0x1113eb70 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)))); }
  if !cpu.zf { pc = 0x1113ebc2; continue; }
  pc = 0x1113eb7a; continue;
 }
 0x1113eb7a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x1113eb9e; continue; }
  pc = 0x1113eb82; continue;
 }
 0x1113eb82 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1113ebc2; continue; }
  pc = 0x1113eb97; continue;
 }
 0x1113eb97 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113ebc2; continue;
 }
 0x1113eb9e => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1113ebc2; continue; }
  pc = 0x1113ebbc; continue;
 }
 0x1113ebbc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113ebc2; continue;
 }
 0x1113ebc2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113ebde; continue;
 }
 0x1113ebde => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x1113ebec; continue; }
  pc = 0x1113ebe9; continue;
 }
 0x1113ebe9 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1113ebec; continue;
 }
 0x1113ebec => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1113ec9b; continue; }
  pc = 0x1113ebfb; continue;
 }
 0x1113ebfb => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x1113ec17; continue; }
  pc = 0x1113ec12; continue;
 }
 0x1113ec12 => {
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x1113ec17; continue;
 }
 0x1113ec17 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x1113ec29; continue; }
  pc = 0x1113ec27; continue;
 }
 0x1113ec27 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x1113ec29; continue;
 }
 0x1113ec29 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x1113ec98; continue; }
  pc = 0x1113ec2d; continue;
 }
 0x1113ec2d => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1113ec80; continue; }
  pc = 0x1113ec38; continue;
 }
 0x1113ec38 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x1113ec5c; continue; }
  pc = 0x1113ec40; continue;
 }
 0x1113ec40 => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1113ec80; continue; }
  pc = 0x1113ec55; continue;
 }
 0x1113ec55 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113ec80; continue;
 }
 0x1113ec5c => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))) & cpu.edx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1113ec80; continue; }
  pc = 0x1113ec7a; continue;
 }
 0x1113ec7a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113ec80; continue;
 }
 0x1113ec80 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  pc = 0x1113ec98; continue;
 }
 0x1113ec98 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1113ec9b; continue;
 }
 0x1113ec9b => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1113ecaa; continue; }
  pc = 0x1113eca1; continue;
 }
 0x1113eca1 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1113ed33; continue; }
  pc = 0x1113ecaa; continue;
 }
 0x1113ecaa => {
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
  if !cpu.zf { pc = 0x1113ed33; continue; }
  pc = 0x1113ecd0; continue;
 }
 0x1113ecd0 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x1113ed07; continue; }
  pc = 0x1113ece2; continue;
 }
 0x1113ece2 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113ecf6; continue; }
  pc = 0x1113ece8; continue;
 }
 0x1113ece8 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113ecf6; continue;
 }
 0x1113ecf6 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113ed30; continue;
 }
 0x1113ed07 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113ed1d; continue; }
  pc = 0x1113ed0d; continue;
 }
 0x1113ed0d => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113ed1d; continue;
 }
 0x1113ed1d => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113ed30; continue;
 }
 0x1113ed30 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x1113ed33; continue;
 }
 0x1113ed33 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x1113ee3e; continue; }
  pc = 0x1113ed44; continue;
 }
 0x1113ed44 => {
  { let v: u32 = cpu.r32(0x112ce8f8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113ee30; continue; }
  pc = 0x1113ed51; continue;
 }
 0x1113ed51 => {
  { let v: u32 = cpu.r32(0x112ce8f0u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11153070u32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 15u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.ecx = v; }
  { let v: u32 = 0x8000u32; cpu.ebx = v; }
  { let v = 0x4000u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1113ed71); cpu.call(t);
  { let v: u32 = cpu.r32(0x112ce8f0u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x112ce8f8u32); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x112ce8f8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce8f0u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) & 0x0u32; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0x112ce8f8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.dec8(cpu.r8(0x43u32.wrapping_add(cpu.eax))); cpu.w8(0x43u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x112ce8f8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x43u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x1113edbe; continue; }
  pc = 0x1113edb5; continue;
 }
 0x1113edb5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) & 0xfffffffeu32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x112ce8f8u32); cpu.eax = v; }
  pc = 0x1113edbe; continue;
 }
 0x1113edbe => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1113ee30; continue; }
  pc = 0x1113edc4; continue;
 }
 0x1113edc4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1113edcc); cpu.call(t);
  { let v: u32 = cpu.r32(0x112ce8f8u32); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.r32(0x11153008u32); cpu.push(0x1113ede2); cpu.call(t);
  { let v: u32 = cpu.r32(0x112ce8fcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce900u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x112ce8f8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113ee0b); f_11140c00(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x112ce8fcu32)); cpu.w32(0x112ce8fcu32, v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x112ce8f8u32)); }
  if (cpu.cf || cpu.zf) { pc = 0x1113ee22; continue; }
  pc = 0x1113ee1f; continue;
 }
 0x1113ee1f => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x14u32); cpu.eax = v; }
  pc = 0x1113ee22; continue;
 }
 0x1113ee22 => {
  { let v: u32 = cpu.r32(0x112ce900u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x112ce8f4u32, v); }
  pc = 0x1113ee33; continue;
 }
 0x1113ee30 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1113ee33; continue;
 }
 0x1113ee33 => {
  { let v: u32 = cpu.eax; cpu.w32(0x112ce8f8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x112ce8f0u32, v); }
  pc = 0x1113ee3e; continue;
 }
 0x1113ee3e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113ee43(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113ee43); }
 let mut pc: u32 = 0x1113ee43;
 loop { match pc {
 0x1113ee43 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x112ce8fcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce900u32); cpu.edx = v; }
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
  if (cpu.sf == cpu.of) { pc = 0x1113ee83; continue; }
  pc = 0x1113ee75; continue;
 }
 0x1113ee75 => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113ee93; continue;
 }
 0x1113ee83 => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113ee93; continue;
 }
 0x1113ee93 => {
  { let v: u32 = cpu.r32(0x112ce8f4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x1113eeba; continue; }
  pc = 0x1113eea1; continue;
 }
 0x1113eea1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113eeba; continue; }
  pc = 0x1113eeaf; continue;
 }
 0x1113eeaf => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.cf { pc = 0x1113eea1; continue; }
  pc = 0x1113eeba; continue;
 }
 0x1113eeba => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x1113ef38; continue; }
  pc = 0x1113eebf; continue;
 }
 0x1113eebf => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x1113eec1; continue;
 }
 0x1113eec1 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x1113eedd; continue; }
  pc = 0x1113eec8; continue;
 }
 0x1113eec8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113eedb; continue; }
  pc = 0x1113eed6; continue;
 }
 0x1113eed6 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x1113eec1; continue;
 }
 0x1113eedb => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x1113eedd; continue;
 }
 0x1113eedd => {
  if !cpu.zf { pc = 0x1113ef38; continue; }
  pc = 0x1113eedf; continue;
 }
 0x1113eedf => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x1113eef5; continue; }
  pc = 0x1113eee4; continue;
 }
 0x1113eee4 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x1113eef2; continue; }
  pc = 0x1113eeea; continue;
 }
 0x1113eeea => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113eedf; continue;
 }
 0x1113eef2 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  pc = 0x1113eef5; continue;
 }
 0x1113eef5 => {
  if !cpu.zf { pc = 0x1113ef1d; continue; }
  pc = 0x1113eef7; continue;
 }
 0x1113eef7 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x1113eef9; continue;
 }
 0x1113eef9 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x1113ef0d; continue; }
  pc = 0x1113ef00; continue;
 }
 0x1113ef00 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x1113ef0b; continue; }
  pc = 0x1113ef06; continue;
 }
 0x1113ef06 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x1113eef9; continue;
 }
 0x1113ef0b => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  pc = 0x1113ef0d; continue;
 }
 0x1113ef0d => {
  if !cpu.zf { pc = 0x1113ef1d; continue; }
  pc = 0x1113ef0f; continue;
 }
 0x1113ef0f => {
  cpu.push(0x1113ef14); f_1113f14c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113ef31; continue; }
  pc = 0x1113ef1d; continue;
 }
 0x1113ef1d => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1113ef23); f_1113f1fd(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x1113ef38; continue; }
  pc = 0x1113ef31; continue;
 }
 0x1113ef31 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113f147; continue;
 }
 0x1113ef38 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x112ce8f4u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1113ef5f; continue; }
  pc = 0x1113ef4b; continue;
 }
 0x1113ef4b => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi & cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113ef96; continue; }
  pc = 0x1113ef5f; continue;
 }
 0x1113ef5f => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi & cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if !cpu.zf { pc = 0x1113ef93; continue; }
  pc = 0x1113ef7c; continue;
 }
 0x1113ef7c => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi & cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.edi); cpu.edx = v; }
  if cpu.zf { pc = 0x1113ef7c; continue; }
  pc = 0x1113ef93; continue;
 }
 0x1113ef93 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1113ef96; continue;
 }
 0x1113ef96 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, 0x204u32); cpu.ecx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1113efbf; continue; }
  pc = 0x1113efb2; continue;
 }
 0x1113efb2 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.ecx & cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1113efbf; continue;
 }
 0x1113efbf => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1113efc8; continue; }
  pc = 0x1113efc3; continue;
 }
 0x1113efc3 => {
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1113efbf; continue;
 }
 0x1113efc8 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113efe5; continue; }
  pc = 0x1113efe2; continue;
 }
 0x1113efe2 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113efe5; continue;
 }
 0x1113efe5 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x1113f0fa; continue; }
  pc = 0x1113efed; continue;
 }
 0x1113efed => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x1113f056; continue; }
  pc = 0x1113eff5; continue;
 }
 0x1113eff5 => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if (cpu.sf == cpu.of) { pc = 0x1113f025; continue; }
  pc = 0x1113effa; continue;
 }
 0x1113effa => {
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
  if !cpu.zf { pc = 0x1113f053; continue; }
  pc = 0x1113f01b; continue;
 }
 0x1113f01b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1113f056; continue;
 }
 0x1113f025 => {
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
  if !cpu.zf { pc = 0x1113f053; continue; }
  pc = 0x1113f048; continue;
 }
 0x1113f048 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) & cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1113f056; continue;
 }
 0x1113f053 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x1113f056; continue;
 }
 0x1113f056 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x1113f106; continue; }
  pc = 0x1113f072; continue;
 }
 0x1113f072 => {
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
  if !cpu.zf { pc = 0x1113f0f7; continue; }
  pc = 0x1113f093; continue;
 }
 0x1113f093 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x1113f0c8; continue; }
  pc = 0x1113f09f; continue;
 }
 0x1113f09f => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x1113f0b6; continue; }
  pc = 0x1113f0ab; continue;
 }
 0x1113f0ab => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1113f0b6; continue;
 }
 0x1113f0b6 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))) | cpu.edi; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1113f0f7; continue;
 }
 0x1113f0c8 => {
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x1113f0e1; continue; }
  pc = 0x1113f0d4; continue;
 }
 0x1113f0d4 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1113f0e1; continue;
 }
 0x1113f0e1 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)) | cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1113f0f7; continue;
 }
 0x1113f0f7 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1113f0fa; continue;
 }
 0x1113f0fa => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1113f109; continue; }
  pc = 0x1113f0fe; continue;
 }
 0x1113f0fe => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x1113f109; continue;
 }
 0x1113f106 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x1113f109; continue;
 }
 0x1113f109 => {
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
  if !cpu.zf { pc = 0x1113f13f; continue; }
  pc = 0x1113f125; continue;
 }
 0x1113f125 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x112ce8f8u32)); }
  if !cpu.zf { pc = 0x1113f13f; continue; }
  pc = 0x1113f12d; continue;
 }
 0x1113f12d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x112ce8f0u32)); }
  if !cpu.zf { pc = 0x1113f13f; continue; }
  pc = 0x1113f138; continue;
 }
 0x1113f138 => {
  { let v: u32 = cpu.and32(cpu.r32(0x112ce8f8u32), 0x0u32); cpu.w32(0x112ce8f8u32, v); }
  pc = 0x1113f13f; continue;
 }
 0x1113f13f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x1113f147; continue;
 }
 0x1113f147 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f14c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f14c); }
 let mut pc: u32 = 0x1113f14c;
 loop { match pc {
 0x1113f14c => {
  { let v: u32 = cpu.r32(0x112ce8fcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce8ecu32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1113f18f; continue; }
  pc = 0x1113f15f; continue;
 }
 0x1113f15f => {
  { let v: u32 = 0x50u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x112ce900u32); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.r32(0x1115302cu32); cpu.push(0x1113f17a); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1113f1df; continue; }
  pc = 0x1113f17e; continue;
 }
 0x1113f17e => {
  { let v: u32 = cpu.r32(0x112ce8ecu32).wrapping_add(0x10u32); cpu.w32(0x112ce8ecu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce900u32, v); }
  { let v: u32 = cpu.r32(0x112ce8fcu32); cpu.eax = v; }
  pc = 0x1113f18f; continue;
 }
 0x1113f18f => {
  { let v: u32 = cpu.r32(0x112ce900u32); cpu.ecx = v; }
  { let v = 0x41c4u32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  let t = cpu.r32(0x11153004u32); cpu.push(0x1113f1ae); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x1113f1df; continue; }
  pc = 0x1113f1b5; continue;
 }
 0x1113f1b5 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x2000u32; cpu.push(v); }
  { let v = 0x100000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x11153078u32); cpu.push(0x1113f1c8); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1113f1e3; continue; }
  pc = 0x1113f1cf; continue;
 }
 0x1113f1cf => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.r32(0x11153008u32); cpu.push(0x1113f1df); cpu.call(t);
  pc = 0x1113f1df; continue;
 }
 0x1113f1df => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113f1fa; continue;
 }
 0x1113f1e3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x112ce8fcu32)); cpu.w32(0x112ce8fcu32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1113f1fa; continue;
 }
 0x1113f1fa => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f1fd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f1fd); }
 let mut pc: u32 = 0x1113f1fd;
 loop { match pc {
 0x1113f1fd => {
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
  pc = 0x1113f20f; continue;
 }
 0x1113f20f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1113f218; continue; }
  pc = 0x1113f213; continue;
 }
 0x1113f213 => {
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1113f20f; continue;
 }
 0x1113f218 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x204u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = 0x144u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113f22d; continue;
 }
 0x1113f22d => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x1113f22d; continue; }
  pc = 0x1113f239; continue;
 }
 0x1113f239 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 15u32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.edi = v; }
  { let v = 0x1000u32; cpu.push(v); }
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x11153078u32); cpu.push(0x1113f254); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113f260; continue; }
  pc = 0x1113f258; continue;
 }
 0x1113f258 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1113f2f3; continue;
 }
 0x1113f260 => {
  { let v: u32 = 0x7000u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1113f2a6; continue; }
  pc = 0x1113f26a; continue;
 }
 0x1113f26a => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x1113f26d; continue;
 }
 0x1113f26d => {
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
  if (cpu.cf || cpu.zf) { pc = 0x1113f26d; continue; }
  pc = 0x1113f2a6; continue;
 }
 0x1113f2a6 => {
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
  if !cpu.zf { pc = 0x1113f2e3; continue; }
  pc = 0x1113f2e0; continue;
 }
 0x1113f2e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113f2e3; continue;
 }
 0x1113f2e3 => {
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1113f2f3; continue;
 }
 0x1113f2f3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f2f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f2f8); }
 let mut pc: u32 = 0x1113f2f8;
 loop { match pc {
 0x1113f2f8 => {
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
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113f4a6; continue; }
  pc = 0x1113f347; continue;
 }
 0x1113f347 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1113f49f; continue; }
  pc = 0x1113f350; continue;
 }
 0x1113f350 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113f49f; continue; }
  pc = 0x1113f35a; continue;
 }
 0x1113f35a => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 4u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3fu32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x1113f36f; continue; }
  pc = 0x1113f369; continue;
 }
 0x1113f369 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113f36f; continue;
 }
 0x1113f36f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x1113f3bf; continue; }
  pc = 0x1113f377; continue;
 }
 0x1113f377 => {
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if !cpu.cf { pc = 0x1113f39b; continue; }
  pc = 0x1113f37c; continue;
 }
 0x1113f37c => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1113f3bf; continue; }
  pc = 0x1113f394; continue;
 }
 0x1113f394 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113f3bf; continue;
 }
 0x1113f39b => {
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffe0u32); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1113f3bf; continue; }
  pc = 0x1113f3b9; continue;
 }
 0x1113f3b9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113f3bf; continue;
 }
 0x1113f3bf => {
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
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113f48d; continue; }
  pc = 0x1113f3e3; continue;
 }
 0x1113f3e3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x1113f3f9; continue; }
  pc = 0x1113f3f6; continue;
 }
 0x1113f3f6 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1113f3f9; continue;
 }
 0x1113f3f9 => {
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
  if !cpu.zf { pc = 0x1113f47b; continue; }
  pc = 0x1113f41f; continue;
 }
 0x1113f41f => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x13u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x1113f452; continue; }
  pc = 0x1113f431; continue;
 }
 0x1113f431 => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113f445; continue; }
  pc = 0x1113f437; continue;
 }
 0x1113f437 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113f445; continue;
 }
 0x1113f445 => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x1113f477; continue;
 }
 0x1113f452 => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113f468; continue; }
  pc = 0x1113f458; continue;
 }
 0x1113f458 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113f468; continue;
 }
 0x1113f468 => {
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  pc = 0x1113f477; continue;
 }
 0x1113f477 => {
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113f47b; continue;
 }
 0x1113f47b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x1113f490; continue;
 }
 0x1113f48d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1113f490; continue;
 }
 0x1113f490 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x1113f5e6; continue;
 }
 0x1113f49f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113f5e9; continue;
 }
 0x1113f4a6 => {
  if (cpu.sf == cpu.of) { pc = 0x1113f5e6; continue; }
  pc = 0x1113f4ac; continue;
 }
 0x1113f4ac => {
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
  if (cpu.cf || cpu.zf) { pc = 0x1113f4d1; continue; }
  pc = 0x1113f4ce; continue;
 }
 0x1113f4ce => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113f4d1; continue;
 }
 0x1113f4d1 => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x1113f560; continue; }
  pc = 0x1113f4db; continue;
 }
 0x1113f4db => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3fu32); }
  if (cpu.cf || cpu.zf) { pc = 0x1113f4ea; continue; }
  pc = 0x1113f4e7; continue;
 }
 0x1113f4e7 => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113f4ea; continue;
 }
 0x1113f4ea => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x1113f539; continue; }
  pc = 0x1113f4f2; continue;
 }
 0x1113f4f2 => {
  { cpu.sub32(cpu.esi, 0x20u32); }
  if !cpu.cf { pc = 0x1113f515; continue; }
  pc = 0x1113f4f7; continue;
 }
 0x1113f4f7 => {
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.esi))); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1113f536; continue; }
  pc = 0x1113f50e; continue;
 }
 0x1113f50e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113f536; continue;
 }
 0x1113f515 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u8 = cpu.dec8(cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1113f536; continue; }
  pc = 0x1113f530; continue;
 }
 0x1113f530 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) & cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113f536; continue;
 }
 0x1113f536 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x1113f539; continue;
 }
 0x1113f539 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x1113f560; continue; }
  pc = 0x1113f55d; continue;
 }
 0x1113f55d => {
  { let v = 0x3fu32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1113f560; continue;
 }
 0x1113f560 => {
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
  if !cpu.zf { pc = 0x1113f5dd; continue; }
  pc = 0x1113f581; continue;
 }
 0x1113f581 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, 0x20u32); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  if !cpu.cf { pc = 0x1113f5b4; continue; }
  pc = 0x1113f593; continue;
 }
 0x1113f593 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113f5a7; continue; }
  pc = 0x1113f599; continue;
 }
 0x1113f599 => {
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113f5a7; continue;
 }
 0x1113f5a7 => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x1113f5d9; continue;
 }
 0x1113f5b4 => {
  { cpu.sub8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x1113f5ca; continue; }
  pc = 0x1113f5ba; continue;
 }
 0x1113f5ba => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, (cpu.ecx & 0xff)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)) | cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1113f5ca; continue;
 }
 0x1113f5ca => {
  { let v: u32 = 0xc4u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x80000000u32; cpu.edx = v; }
  pc = 0x1113f5d9; continue;
 }
 0x1113f5d9 => {
  { let v: u32 = cpu.shr32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1113f5dd; continue;
 }
 0x1113f5dd => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x1113f5e6; continue;
 }
 0x1113f5e6 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1113f5e9; continue;
 }
 0x1113f5e9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f5f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f5f0); }
 let mut pc: u32 = 0x1113f5f0;
 loop { match pc {
 0x1113f5f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, 0x3u32); }
  if !cpu.zf { pc = 0x1113f63c; continue; }
  pc = 0x1113f600; continue;
 }
 0x1113f600 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1113f634; continue; }
  pc = 0x1113f606; continue;
 }
 0x1113f606 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1113f630; continue; }
  pc = 0x1113f60a; continue;
 }
 0x1113f60a => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1113f634; continue; }
  pc = 0x1113f60f; continue;
 }
 0x1113f60f => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x1113f630; continue; }
  pc = 0x1113f613; continue;
 }
 0x1113f613 => {
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x2u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1113f634; continue; }
  pc = 0x1113f61b; continue;
 }
 0x1113f61b => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1113f630; continue; }
  pc = 0x1113f61f; continue;
 }
 0x1113f61f => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x3u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1113f634; continue; }
  pc = 0x1113f624; continue;
 }
 0x1113f624 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if !cpu.zf { pc = 0x1113f600; continue; }
  pc = 0x1113f62e; continue;
 }
 0x1113f62e => {
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x1113f630; continue;
 }
 0x1113f630 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113f634 => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113f63c => {
  { cpu.and32(cpu.edx, 0x1u32); }
  if cpu.zf { pc = 0x1113f658; continue; }
  pc = 0x1113f644; continue;
 }
 0x1113f644 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1113f634; continue; }
  pc = 0x1113f64b; continue;
 }
 0x1113f64b => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1113f630; continue; }
  pc = 0x1113f650; continue;
 }
 0x1113f650 => {
  { cpu.and32(cpu.edx, 0x2u32); }
  if cpu.zf { pc = 0x1113f600; continue; }
  pc = 0x1113f658; continue;
 }
 0x1113f658 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1113f634; continue; }
  pc = 0x1113f662; continue;
 }
 0x1113f662 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1113f630; continue; }
  pc = 0x1113f666; continue;
 }
 0x1113f666 => {
  { cpu.sub8(((cpu.eax >> 8) as u8), cpu.r8(0x1u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x1113f634; continue; }
  pc = 0x1113f66b; continue;
 }
 0x1113f66b => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x1113f630; continue; }
  pc = 0x1113f66f; continue;
 }
 0x1113f66f => {
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  pc = 0x1113f600; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f674(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f674); }
 let mut pc: u32 = 0x1113f674;
 loop { match pc {
 0x1113bdd8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11158630u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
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
  cpu.push(0x1113be07); f_1113bcd1(cpu);
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x1113be2b; continue; }
  pc = 0x1113be0c; continue;
 }
 0x1113be0c => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be18); f_1113bcd1(cpu);
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1113be1b); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113be2b; continue;
 }
 0x1113be2b => {
  { let v: u32 = cpu.or32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1113be34); f_1113be34(cpu);
  f_1113be34(cpu); return;
 }
 0x1113f674 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xe06d7363u32); }
  if !cpu.zf { pc = 0x1113f697; continue; }
  pc = 0x1113f683; continue;
 }
 0x1113f683 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x1113f697; continue; }
  pc = 0x1113f689; continue;
 }
 0x1113f689 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x19930520u32); }
  if !cpu.zf { pc = 0x1113f697; continue; }
  pc = 0x1113f692; continue;
 }
 0x1113f692 => {
  pc = 0x1113bdd8; continue;
 }
 0x1113f697 => {
  { let v: u32 = cpu.r32(0x112cde00u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113f6b4; continue; }
  pc = 0x1113f6a0; continue;
 }
 0x1113f6a0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1113f6a6); f_11140bdd(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113f6b4; continue; }
  pc = 0x1113f6ab; continue;
 }
 0x1113f6ab => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x112cde00u32); cpu.push(0x1113f6b2); cpu.call(t);
  pc = 0x1113f6b6; continue;
 }
 0x1113f6b4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113f6b6; continue;
 }
 0x1113f6b6 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f6ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f6ba); }
 let mut pc: u32 = 0x1113f6ba;
 loop { match pc {
 0x1113f6ba => {
  { let v = 0x1113f674u32; cpu.push(v); }
  let t = cpu.r32(0x11153080u32); cpu.push(0x1113f6c5); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x112cde00u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f6cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f6cb); }
 let mut pc: u32 = 0x1113f6cb;
 loop { match pc {
 0x1113f6cb => {
  { let v = cpu.r32(0x112cde00u32); cpu.push(v); }
  let t = cpu.r32(0x11153080u32); cpu.push(0x1113f6d7); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f6d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f6d8); }
 let mut pc: u32 = 0x1113f6d8;
 loop { match pc {
 0x1113f6d8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x111587d0u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x112cde30u32), cpu.edi); }
  if !cpu.zf { pc = 0x1113f74e; continue; }
  pc = 0x1113f708; continue;
 }
 0x1113f708 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x111587ccu32; cpu.push(v); }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x11153000u32); cpu.push(0x1113f720); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113f72c; continue; }
  pc = 0x1113f724; continue;
 }
 0x1113f724 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x112cde30u32, v); }
  pc = 0x1113f74e; continue;
 }
 0x1113f72c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x111587c8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x1115308cu32); cpu.push(0x1113f73c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f744; continue;
 }
 0x1113f744 => {
  { let v: u32 = 0x2u32; cpu.w32(0x112cde30u32, v); }
  pc = 0x1113f74e; continue;
 }
 0x1113f74e => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1113f763; continue; }
  pc = 0x1113f753; continue;
 }
 0x1113f753 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1113f75e); f_1113f8fc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113f763; continue;
 }
 0x1113f763 => {
  { let v: u32 = cpu.r32(0x112cde30u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1113f78a; continue; }
  pc = 0x1113f76d; continue;
 }
 0x1113f76d => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x1115308cu32); cpu.push(0x1113f785); cpu.call(t);
  pc = 0x1113f868; continue;
 }
 0x1113f78a => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f793; continue;
 }
 0x1113f793 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x1113f7a0; continue; }
  pc = 0x1113f798; continue;
 }
 0x1113f798 => {
  { let v: u32 = cpu.r32(0x112cde28u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113f7a0; continue;
 }
 0x1113f7a0 => {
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
  let t = cpu.r32(0x11153088u32); cpu.push(0x1113f7bd); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f7ca; continue;
 }
 0x1113f7ca => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x1113f7da); f_1113a080(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113f7fb; continue;
 }
 0x1113f7fb => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f800; continue;
 }
 0x1113f800 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153088u32); cpu.push(0x1113f815); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f819; continue;
 }
 0x1113f819 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153000u32); cpu.push(0x1113f82b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f834; continue;
 }
 0x1113f834 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x1113f87a; continue; }
  pc = 0x1113f83a; continue;
 }
 0x1113f83a => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1113f8f5; continue; }
  pc = 0x1113f843; continue;
 }
 0x1113f843 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113f866; continue; }
  pc = 0x1113f848; continue;
 }
 0x1113f848 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153000u32); cpu.push(0x1113f85e); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113f8f5; continue; }
  pc = 0x1113f866; continue;
 }
 0x1113f866 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113f868; continue;
 }
 0x1113f868 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113f87a => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x1113f88e); f_1113a080(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113f8ae; continue;
 }
 0x1113f8ae => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f8b2; continue;
 }
 0x1113f8b2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153000u32); cpu.push(0x1113f8c6); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f8ca; continue;
 }
 0x1113f8ca => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1113f8d5; continue; }
  pc = 0x1113f8d1; continue;
 }
 0x1113f8d1 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1113f8db; continue;
 }
 0x1113f8d5 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x1113f8db; continue;
 }
 0x1113f8db => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153084u32); cpu.push(0x1113f8eb); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f8f5; continue;
 }
 0x1113f8f5 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1113f868; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f7e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f7e8); }
 let mut pc: u32 = 0x1113f7e8;
 loop { match pc {
 0x1113f7e8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f7ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f7ec); }
 let mut pc: u32 = 0x1113f7ec;
 loop { match pc {
 0x1113f7ec => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f800; continue;
 }
 0x1113f800 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153088u32); cpu.push(0x1113f815); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f819; continue;
 }
 0x1113f819 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153000u32); cpu.push(0x1113f82b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f834; continue;
 }
 0x1113f834 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebp)), 0x4u8); }
  if cpu.zf { pc = 0x1113f87a; continue; }
  pc = 0x1113f83a; continue;
 }
 0x1113f83a => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1113f8f5; continue; }
  pc = 0x1113f843; continue;
 }
 0x1113f843 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1113f866; continue; }
  pc = 0x1113f848; continue;
 }
 0x1113f848 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153000u32); cpu.push(0x1113f85e); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1113f8f5; continue; }
  pc = 0x1113f866; continue;
 }
 0x1113f866 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113f868; continue;
 }
 0x1113f868 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113f87a => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x1113f88e); f_1113a080(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113f8ae; continue;
 }
 0x1113f8ae => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f8b2; continue;
 }
 0x1113f8b2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153000u32); cpu.push(0x1113f8c6); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f8ca; continue;
 }
 0x1113f8ca => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1113f8d5; continue; }
  pc = 0x1113f8d1; continue;
 }
 0x1113f8d1 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1113f8db; continue;
 }
 0x1113f8d5 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x1113f8db; continue;
 }
 0x1113f8db => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153084u32); cpu.push(0x1113f8eb); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f8f5; continue;
 }
 0x1113f8f5 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1113f868; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f89c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f89c); }
 let mut pc: u32 = 0x1113f89c;
 loop { match pc {
 0x1113f89c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f8a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f8a0); }
 let mut pc: u32 = 0x1113f8a0;
 loop { match pc {
 0x1113f866 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1113f868; continue;
 }
 0x1113f868 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113f8a0 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f8b2; continue;
 }
 0x1113f8b2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153000u32); cpu.push(0x1113f8c6); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f8ca; continue;
 }
 0x1113f8ca => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1113f8d5; continue; }
  pc = 0x1113f8d1; continue;
 }
 0x1113f8d1 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1113f8db; continue;
 }
 0x1113f8d5 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  pc = 0x1113f8db; continue;
 }
 0x1113f8db => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153084u32); cpu.push(0x1113f8eb); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.zf { pc = 0x1113f866; continue; }
  pc = 0x1113f8f5; continue;
 }
 0x1113f8f5 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1113f868; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113f8fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113f8fc); }
 let mut pc: u32 = 0x1113f8fc;
 loop { match pc {
 0x1113f8fc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1113f919; continue; }
  pc = 0x1113f90c; continue;
 }
 0x1113f90c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1113f919; continue; }
  pc = 0x1113f911; continue;
 }
 0x1113f911 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1113f90c; continue; }
  pc = 0x1113f919; continue;
 }
 0x1113f919 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.zf { pc = 0x1113f924; continue; }
  pc = 0x1113f91f; continue;
 }
 0x1113f91f => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113f924 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113fa3d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113fa3d); }
 let mut pc: u32 = 0x1113fa3d;
 loop { match pc {
 0x1113fa3d => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113fa42(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113fa42); }
 let mut pc: u32 = 0x1113fa42;
 loop { match pc {
 0x1113fa42 => {
  { let v = cpu.st(0); cpu.wf80(0xffffff62u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf80(0xffffff62u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0xffffff69u32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x1113fa5f; continue; }
  pc = 0x1113fa57; continue;
 }
 0x1113fa57 => {
  { let v: u8 = 0x7u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113fa5f => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0) + cpu.rf64(0x1118c1b4u32); cpu.set_st(0, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113fb17(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113fb17); }
 let mut pc: u32 = 0x1113fb17;
 loop { match pc {
 0x1113fb17 => {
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
  cpu.push(0x1113fb40); f_11142d5a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x27fu16); }
  if cpu.zf { pc = 0x1113fb51; continue; }
  pc = 0x1113fb4e; continue;
 }
 0x1113fb4e => {
  { cpu.fpu_control = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); }
  pc = 0x1113fb51; continue;
 }
 0x1113fb51 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113fb75(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113fb75); }
 let mut pc: u32 = 0x1113fb75;
 loop { match pc {
 0x1113fb75 => {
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
pub fn f_1113fb8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113fb8c); }
 let mut pc: u32 = 0x1113fb8c;
 loop { match pc {
 0x1113fb8c => {
  { cpu.and32(cpu.eax, 0x80000u32); }
  if cpu.zf { pc = 0x1113fb99; continue; }
  pc = 0x1113fb93; continue;
 }
 0x1113fb93 => {
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113fb99 => {
  { let v = cpu.st(0) + cpu.rf64(0x111587f0u32); cpu.set_st(0, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113fbe8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113fbe8); }
 let mut pc: u32 = 0x1113fbe8;
 loop { match pc {
 0x1113fbe8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ff00000u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x1113fbf9; continue; }
  pc = 0x1113fbf8; continue;
 }
 0x1113fbf8 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113fbf9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113fd01(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113fd01); }
 let mut pc: u32 = 0x1113fd01;
 loop { match pc {
 0x1113fa28 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113fd01 => {
  { let v: u8 = 0xfeu8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) ^ ((cpu.ecx >> 8) as u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.fpush(std::f64::consts::LOG2_E); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.push(0x1113fd13); f_1113fe4e(cpu);
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.and8(cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1113fd34; continue; }
  pc = 0x1113fd20; continue;
 }
 0x1113fd20 => {
  { cpu.fpush(1.0); }
  { cpu.sub32(cpu.r32(0x112cdd2cu32), 0x1u32); }
  if cpu.zf { pc = 0x1113fd2f; continue; }
  pc = 0x1113fd2b; continue;
 }
 0x1113fd2b => {
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x1113fd34; continue;
 }
 0x1113fd2f => {
  cpu.push(0x1113fd34); f_11143621(cpu);
  pc = 0x1113fd34; continue;
 }
 0x1113fd34 => {
  { cpu.and8((cpu.edx as u8), 0x40u8); }
  if !cpu.zf { pc = 0x1113fd3b; continue; }
  pc = 0x1113fd39; continue;
 }
 0x1113fd39 => {
  { cpu.fscale(); }
  pc = 0x1113fd3b; continue;
 }
 0x1113fd3b => {
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x1113fd41; continue; }
  pc = 0x1113fd3f; continue;
 }
 0x1113fd3f => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1113fd41; continue;
 }
 0x1113fd41 => {
  pc = 0x1113fa28; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113fe41(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113fe41); }
 let mut pc: u32 = 0x1113fe41;
 loop { match pc {
 0x1113fa36 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113fdf4 => {
  pc = 0x1113fa36; continue;
 }
 0x1113fe41 => {
  { let v: u8 = cpu.or8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  if !cpu.zf { pc = 0x1113fdf4; continue; }
  pc = 0x1113fe45; continue;
 }
 0x1113fe45 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1118c1d0u32); cpu.fpush(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1113fe4e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1113fe4e); }
 let mut pc: u32 = 0x1113fe4e;
 loop { match pc {
 0x1113fa36 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113fe00 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  {  }
  { cpu.and8(cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x1113fe23; continue; }
  pc = 0x1113fe14; continue;
 }
 0x1113fe14 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1118c1d0u32); cpu.fpush(v); }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x1113fe22; continue; }
  pc = 0x1113fe20; continue;
 }
 0x1113fe20 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1113fe22; continue;
 }
 0x1113fe22 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1113fe23 => {
  { let v: u8 = 0x4u8; cpu.w8(0xffffff70u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1113fa36; continue;
 }
 0x1113fe4e => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.rf80(0x1118c1eeu32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  {  }
  { cpu.and8(cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)), 0x41u8); }
  if !cpu.zf { pc = 0x1113fe00; continue; }
  pc = 0x1113fe6b; continue;
 }
 0x1113fe6b => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u8 = cpu.r8(0xffffff61u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffff60u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114008c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114008c); }
 let mut pc: u32 = 0x1114008c;
 loop { match pc {
 0x1114008c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x480u32; cpu.push(v); }
  cpu.push(0x1114009f); f_1113a34d(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x111400ae; continue; }
  pc = 0x111400a6; continue;
 }
 0x111400a6 => {
  { let v = 0x1bu32; cpu.push(v); }
  cpu.push(0x111400ad); f_1113b10c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x111400ae; continue;
 }
 0x111400ae => {
  { let v: u32 = cpu.esi; cpu.w32(0x112ce7e0u32, v); }
  { let v: u32 = 0x20u32; cpu.w32(0x112ce8e0u32, v); }
  { let v: u32 = 0x480u32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x111400c4; continue;
 }
 0x111400c4 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.cf { pc = 0x111400e6; continue; }
  pc = 0x111400c8; continue;
 }
 0x111400c8 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x112ce7e0u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  pc = 0x111400c4; continue;
 }
 0x111400e6 => {
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111530a0u32); cpu.push(0x111400f0); cpu.call(t);
  { cpu.sub16(cpu.r16(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x111401cc; continue; }
  pc = 0x111400fb; continue;
 }
 0x111400fb => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111401cc; continue; }
  pc = 0x11140106; continue;
 }
 0x11140106 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x800u32; cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1114011c; continue; }
  pc = 0x1114011a; continue;
 }
 0x1114011a => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1114011c; continue;
 }
 0x1114011c => {
  { cpu.sub32(cpu.r32(0x112ce8e0u32), cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x1114017a; continue; }
  pc = 0x11140124; continue;
 }
 0x11140124 => {
  { let v: u32 = 0x112ce7e4u32; cpu.esi = v; }
  pc = 0x11140129; continue;
 }
 0x11140129 => {
  { let v = 0x480u32; cpu.push(v); }
  cpu.push(0x11140133); f_1113a34d(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x11140174; continue; }
  pc = 0x11140138; continue;
 }
 0x11140138 => {
  { let v: u32 = cpu.r32(0x112ce8e0u32).wrapping_add(0x20u32); cpu.w32(0x112ce8e0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x480u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x11140147; continue;
 }
 0x11140147 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x11140167; continue; }
  pc = 0x1114014b; continue;
 }
 0x1114014b => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x480u32); cpu.ecx = v; }
  pc = 0x11140147; continue;
 }
 0x11140167 => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x112ce8e0u32), cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x11140129; continue; }
  pc = 0x11140172; continue;
 }
 0x11140172 => {
  pc = 0x1114017a; continue;
 }
 0x11140174 => {
  { let v: u32 = cpu.r32(0x112ce8e0u32); cpu.edi = v; }
  pc = 0x1114017a; continue;
 }
 0x1114017a => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111401cc; continue; }
  pc = 0x11140180; continue;
 }
 0x11140180 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x111401c2; continue; }
  pc = 0x1114018a; continue;
 }
 0x1114018a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x111401c2; continue; }
  pc = 0x11140190; continue;
 }
 0x11140190 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if !cpu.zf { pc = 0x1114019f; continue; }
  pc = 0x11140194; continue;
 }
 0x11140194 => {
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x1115309cu32); cpu.push(0x1114019b); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111401c2; continue; }
  pc = 0x1114019f; continue;
 }
 0x1114019f => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x111401c2; continue;
 }
 0x111401c2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x11140180; continue; }
  pc = 0x111401cc; continue;
 }
 0x111401cc => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x111401ce; continue;
 }
 0x111401ce => {
  { let v: u32 = cpu.r32(0x112ce7e0u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0xffffffffu32); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if !cpu.zf { pc = 0x1114022d; continue; }
  pc = 0x111401e0; continue;
 }
 0x111401e0 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u8 = 0x81u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x111401ed; continue; }
  pc = 0x111401e8; continue;
 }
 0x111401e8 => {
  { let v = 0xfffffff6u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x111401f7; continue;
 }
 0x111401ed => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffff5u32); cpu.eax = v; }
  pc = 0x111401f7; continue;
 }
 0x111401f7 => {
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153098u32); cpu.push(0x111401fe); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1114021c; continue; }
  pc = 0x11140205; continue;
 }
 0x11140205 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x1115309cu32); cpu.push(0x1114020c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1114021c; continue; }
  pc = 0x11140210; continue;
 }
 0x11140210 => {
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x11140222; continue; }
  pc = 0x1114021c; continue;
 }
 0x1114021c => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x40u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x11140231; continue;
 }
 0x11140222 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x11140231; continue; }
  pc = 0x11140227; continue;
 }
 0x11140227 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x8u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x11140231; continue;
 }
 0x1114022d => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)) | 0x80u8; cpu.w8(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x11140231; continue;
 }
 0x11140231 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x111401ce; continue; }
  pc = 0x11140237; continue;
 }
 0x11140237 => {
  { let v = cpu.r32(0x112ce8e0u32); cpu.push(v); }
  let t = cpu.r32(0x11153094u32); cpu.push(0x11140243); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140248(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140248); }
 let mut pc: u32 = 0x11140248;
 loop { match pc {
 0x11140248 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x112ce7e0u32; cpu.esi = v; }
  pc = 0x11140250; continue;
 }
 0x11140250 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1114028d; continue; }
  pc = 0x11140256; continue;
 }
 0x11140256 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.cf { pc = 0x11140282; continue; }
  pc = 0x11140261; continue;
 }
 0x11140261 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.edi); cpu.ebx = v; }
  pc = 0x11140264; continue;
 }
 0x11140264 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x11140271; continue; }
  pc = 0x1114026a; continue;
 }
 0x1114026a => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x11153074u32); cpu.push(0x11140271); cpu.call(t);
  pc = 0x11140271; continue;
 }
 0x11140271 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x24u32); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x24u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x11140264; continue; }
  pc = 0x11140282; continue;
 }
 0x11140282 => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x11140289); f_1113a3d9(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114028d; continue;
 }
 0x1114028d => {
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x112ce8e0u32); }
  if (cpu.sf != cpu.of) { pc = 0x11140250; continue; }
  pc = 0x11140298; continue;
 }
 0x11140298 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114029c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114029c); }
 let mut pc: u32 = 0x1114029c;
 loop { match pc {
 0x1114029c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x112cf928u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x111402ae; continue; }
  pc = 0x111402a9; continue;
 }
 0x111402a9 => {
  cpu.push(0x111402ae); f_11144025(cpu);
  pc = 0x111402ae; continue;
 }
 0x111402ae => {
  { let v: u32 = cpu.r32(0x112cdd34u32); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x111402b6; continue;
 }
 0x111402b6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x111402ce; continue; }
  pc = 0x111402bc; continue;
 }
 0x111402bc => {
  { cpu.sub8((cpu.eax as u8), 0x3du8); }
  if cpu.zf { pc = 0x111402c1; continue; }
  pc = 0x111402c0; continue;
 }
 0x111402c0 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x111402c1; continue;
 }
 0x111402c1 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111402c7); f_1113d710(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  pc = 0x111402b6; continue;
 }
 0x111402ce => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111402db); f_1113a34d(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  { let v: u32 = cpu.esi; cpu.w32(0x112cdd64u32, v); }
  if !cpu.zf { pc = 0x111402f0; continue; }
  pc = 0x111402e8; continue;
 }
 0x111402e8 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x111402ef); f_1113b10c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x111402f0; continue;
 }
 0x111402f0 => {
  { let v: u32 = cpu.r32(0x112cdd34u32); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x11140333; continue; }
  pc = 0x111402fa; continue;
 }
 0x111402fa => {
  { let v = cpu.ebp; cpu.push(v); }
  pc = 0x111402fb; continue;
 }
 0x111402fb => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11140301); f_1113d710(cpu);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x3du8); }
  if cpu.zf { pc = 0x1114032c; continue; }
  pc = 0x1114030a; continue;
 }
 0x1114030a => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x11140310); f_1113a34d(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x1114031f; continue; }
  pc = 0x11140317; continue;
 }
 0x11140317 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x1114031e); f_1113b10c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114031f; continue;
 }
 0x1114031f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x11140327); f_11141b90(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114032c; continue;
 }
 0x1114032c => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x111402fb; continue; }
  pc = 0x11140332; continue;
 }
 0x11140332 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x11140333; continue;
 }
 0x11140333 => {
  { let v = cpu.r32(0x112cdd34u32); cpu.push(v); }
  cpu.push(0x1114033e); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x112cdd34u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x112cf924u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140355(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140355); }
 let mut pc: u32 = 0x11140355;
 loop { match pc {
 0x11140355 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x112cf928u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x1114036c; continue; }
  pc = 0x11140367; continue;
 }
 0x11140367 => {
  cpu.push(0x1114036c); f_11144025(cpu);
  pc = 0x1114036c; continue;
 }
 0x1114036c => {
  { let v: u32 = 0x112cde34u32; cpu.esi = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111530a4u32); cpu.push(0x1114037e); cpu.call(t);
  { let v: u32 = cpu.r32(0x112cf934u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x112cdd74u32, v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x11140391; continue; }
  pc = 0x1114038f; continue;
 }
 0x1114038f => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x11140391; continue;
 }
 0x11140391 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111403a1); f_111403ee(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111403b0); f_1113a34d(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x111403c1; continue; }
  pc = 0x111403b9; continue;
 }
 0x111403b9 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x111403c0); f_1113b10c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x111403c1; continue;
 }
 0x111403c1 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111403d7); f_111403ee(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x112cdd5cu32, v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x112cdd58u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111403ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111403ee); }
 let mut pc: u32 = 0x111403ee;
 loop { match pc {
 0x111403ee => {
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
  if cpu.zf { pc = 0x11140418; continue; }
  pc = 0x11140410; continue;
 }
 0x11140410 => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11140418; continue;
 }
 0x11140418 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x11140461; continue; }
  pc = 0x1114041d; continue;
 }
 0x1114041d => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.edx as u8), 0x22u8); }
  if cpu.zf { pc = 0x1114044f; continue; }
  pc = 0x11140426; continue;
 }
 0x11140426 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1114044f; continue; }
  pc = 0x1114042a; continue;
 }
 0x1114042a => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x112ce6c1u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x11140442; continue; }
  pc = 0x11140436; continue;
 }
 0x11140436 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11140442; continue; }
  pc = 0x1114043c; continue;
 }
 0x1114043c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11140442; continue;
 }
 0x11140442 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1114041d; continue; }
  pc = 0x11140448; continue;
 }
 0x11140448 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1114041d; continue;
 }
 0x1114044f => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11140459; continue; }
  pc = 0x11140455; continue;
 }
 0x11140455 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11140459; continue;
 }
 0x11140459 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x111404a4; continue; }
  pc = 0x1114045e; continue;
 }
 0x1114045e => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x111404a4; continue;
 }
 0x11140461 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1114046c; continue; }
  pc = 0x11140467; continue;
 }
 0x11140467 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1114046c; continue;
 }
 0x1114046c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x112ce6c1u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x11140487; continue; }
  pc = 0x1114047b; continue;
 }
 0x1114047b => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11140486; continue; }
  pc = 0x11140481; continue;
 }
 0x11140481 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11140486; continue;
 }
 0x11140486 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11140487; continue;
 }
 0x11140487 => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x11140495; continue; }
  pc = 0x1114048c; continue;
 }
 0x1114048c => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11140499; continue; }
  pc = 0x11140490; continue;
 }
 0x11140490 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x11140461; continue; }
  pc = 0x11140495; continue;
 }
 0x11140495 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x1114049c; continue; }
  pc = 0x11140499; continue;
 }
 0x11140499 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x111404a4; continue;
 }
 0x1114049c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x111404a4; continue; }
  pc = 0x111404a0; continue;
 }
 0x111404a0 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.esi), v); }
  pc = 0x111404a4; continue;
 }
 0x111404a4 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111404a8; continue;
 }
 0x111404a8 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x11140591; continue; }
  pc = 0x111404b1; continue;
 }
 0x111404b1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x111404bd; continue; }
  pc = 0x111404b8; continue;
 }
 0x111404b8 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if !cpu.zf { pc = 0x111404c0; continue; }
  pc = 0x111404bd; continue;
 }
 0x111404bd => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x111404b1; continue;
 }
 0x111404c0 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x11140591; continue; }
  pc = 0x111404c9; continue;
 }
 0x111404c9 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x111404d5; continue; }
  pc = 0x111404cd; continue;
 }
 0x111404cd => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x111404d5; continue;
 }
 0x111404d5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x111404da; continue;
 }
 0x111404da => {
  { let v: u32 = 0x1u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x111404e3; continue;
 }
 0x111404e3 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5cu8); }
  if !cpu.zf { pc = 0x111404ec; continue; }
  pc = 0x111404e8; continue;
 }
 0x111404e8 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x111404e3; continue;
 }
 0x111404ec => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x22u8); }
  if !cpu.zf { pc = 0x1114051d; continue; }
  pc = 0x111404f1; continue;
 }
 0x111404f1 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1114051b; continue; }
  pc = 0x111404f6; continue;
 }
 0x111404f6 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x1114050a; continue; }
  pc = 0x111404fd; continue;
 }
 0x111404fd => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0x22u8); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.edx = v; }
  if !cpu.zf { pc = 0x1114050a; continue; }
  pc = 0x11140506; continue;
 }
 0x11140506 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1114050d; continue;
 }
 0x1114050a => {
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1114050d; continue;
 }
 0x1114050d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.edx); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1114051b; continue;
 }
 0x1114051b => {
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  pc = 0x1114051d; continue;
 }
 0x1114051d => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11140532; continue; }
  pc = 0x11140524; continue;
 }
 0x11140524 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11140525; continue;
 }
 0x11140525 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1114052d; continue; }
  pc = 0x11140529; continue;
 }
 0x11140529 => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1114052d; continue;
 }
 0x1114052d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { pc = 0x11140525; continue; }
  pc = 0x11140532; continue;
 }
 0x11140532 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11140582; continue; }
  pc = 0x11140538; continue;
 }
 0x11140538 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11140548; continue; }
  pc = 0x1114053e; continue;
 }
 0x1114053e => {
  { cpu.sub8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x11140582; continue; }
  pc = 0x11140543; continue;
 }
 0x11140543 => {
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if cpu.zf { pc = 0x11140582; continue; }
  pc = 0x11140548; continue;
 }
 0x11140548 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1114057c; continue; }
  pc = 0x1114054e; continue;
 }
 0x1114054e => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1114056b; continue; }
  pc = 0x11140552; continue;
 }
 0x11140552 => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x112ce6c1u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x11140564; continue; }
  pc = 0x1114055e; continue;
 }
 0x1114055e => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11140564; continue;
 }
 0x11140564 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1114057a; continue;
 }
 0x1114056b => {
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x112ce6c1u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x1114057a; continue; }
  pc = 0x11140577; continue;
 }
 0x11140577 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1114057a; continue;
 }
 0x1114057a => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1114057c; continue;
 }
 0x1114057c => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x111404da; continue;
 }
 0x11140582 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1114058a; continue; }
  pc = 0x11140586; continue;
 }
 0x11140586 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1114058a; continue;
 }
 0x1114058a => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111404a8; continue;
 }
 0x11140591 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11140598; continue; }
  pc = 0x11140595; continue;
 }
 0x11140595 => {
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11140598; continue;
 }
 0x11140598 => {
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
pub fn f_111405a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111405a2); }
 let mut pc: u32 = 0x111405a2;
 loop { match pc {
 0x111405a2 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x112cdf38u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x111530b4u32); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x111405f0; continue; }
  pc = 0x111405bd; continue;
 }
 0x111405bd => {
  let t = cpu.ebp; cpu.push(0x111405bf); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x111405d1; continue; }
  pc = 0x111405c5; continue;
 }
 0x111405c5 => {
  { let v: u32 = 0x1u32; cpu.w32(0x112cdf38u32, v); }
  pc = 0x111405f9; continue;
 }
 0x111405d1 => {
  let t = cpu.r32(0x111530b0u32); cpu.push(0x111405d7); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x111406cb; continue; }
  pc = 0x111405e1; continue;
 }
 0x111405e1 => {
  { let v: u32 = 0x2u32; cpu.w32(0x112cdf38u32, v); }
  pc = 0x1114067f; continue;
 }
 0x111405f0 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x1114067a; continue; }
  pc = 0x111405f9; continue;
 }
 0x111405f9 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x11140609; continue; }
  pc = 0x111405fd; continue;
 }
 0x111405fd => {
  let t = cpu.ebp; cpu.push(0x111405ff); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x111406cb; continue; }
  pc = 0x11140609; continue;
 }
 0x11140609 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.esi)), (cpu.ebx as u16)); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if cpu.zf { pc = 0x1114061e; continue; }
  pc = 0x11140610; continue;
 }
 0x11140610 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x11140610; continue; }
  pc = 0x11140617; continue;
 }
 0x11140617 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x11140610; continue; }
  pc = 0x1114061e; continue;
 }
 0x1114061e => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11153084u32); cpu.edi = v; }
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
  let t = cpu.edi; cpu.push(0x11140637); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x1114066f; continue; }
  pc = 0x1114063d; continue;
 }
 0x1114063d => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x11140643); f_1113a34d(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x1114066f; continue; }
  pc = 0x1114064c; continue;
 }
 0x1114064c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11140659); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1114066b; continue; }
  pc = 0x1114065d; continue;
 }
 0x1114065d => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x11140666); f_1113a3d9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1114066b; continue;
 }
 0x1114066b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1114066f; continue;
 }
 0x1114066f => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x111530acu32); cpu.push(0x11140676); cpu.call(t);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x111406cd; continue;
 }
 0x1114067a => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x111406cb; continue; }
  pc = 0x1114067f; continue;
 }
 0x1114067f => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if !cpu.zf { pc = 0x1114068f; continue; }
  pc = 0x11140683; continue;
 }
 0x11140683 => {
  let t = cpu.r32(0x111530b0u32); cpu.push(0x11140689); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x111406cb; continue; }
  pc = 0x1114068f; continue;
 }
 0x1114068f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ebx as u8)); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if cpu.zf { pc = 0x1114069f; continue; }
  pc = 0x11140695; continue;
 }
 0x11140695 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x11140695; continue; }
  pc = 0x1114069a; continue;
 }
 0x1114069a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x11140695; continue; }
  pc = 0x1114069f; continue;
 }
 0x1114069f => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x111406aa); f_1113a34d(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x111406b5; continue; }
  pc = 0x111406b1; continue;
 }
 0x111406b1 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x111406c0; continue;
 }
 0x111406b5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111406bd); f_11140870(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x111406c0; continue;
 }
 0x111406c0 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x111530a8u32); cpu.push(0x111406c7); cpu.call(t);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x111406cd; continue;
 }
 0x111406cb => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x111406cd; continue;
 }
 0x111406cd => {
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
pub fn f_111406d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111406d4); }
 let mut pc: u32 = 0x111406d4;
 loop { match pc {
 0x111406d4 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111406da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111406da); }
 let mut pc: u32 = 0x111406da;
 loop { match pc {
 0x111406da => {
  { let v: u32 = cpu.r32(0x112cdd3cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x111406f1; continue; }
  pc = 0x111406e4; continue;
 }
 0x111406e4 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11140712; continue; }
  pc = 0x111406e8; continue;
 }
 0x111406e8 => {
  { cpu.sub32(cpu.r32(0x112cdd40u32), 0x1u32); }
  if !cpu.zf { pc = 0x11140712; continue; }
  pc = 0x111406f1; continue;
 }
 0x111406f1 => {
  { let v = 0xfcu32; cpu.push(v); }
  cpu.push(0x111406fb); f_11140713(cpu);
  { let v: u32 = cpu.r32(0x112cdf3cu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11140707; continue; }
  pc = 0x11140705; continue;
 }
 0x11140705 => {
  let t = cpu.eax; cpu.push(0x11140707); cpu.call(t);
  pc = 0x11140707; continue;
 }
 0x11140707 => {
  { let v = 0xffu32; cpu.push(v); }
  cpu.push(0x11140711); f_11140713(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11140712; continue;
 }
 0x11140712 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140713(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140713); }
 let mut pc: u32 = 0x11140713;
 loop { match pc {
 0x11140713 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x1a4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x1118c258u32; cpu.eax = v; }
  pc = 0x11140726; continue;
 }
 0x11140726 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x11140735; continue; }
  pc = 0x1114072a; continue;
 }
 0x1114072a => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x1118c2e8u32); }
  if (cpu.sf != cpu.of) { pc = 0x11140726; continue; }
  pc = 0x11140735; continue;
 }
 0x11140735 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x1118c258u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x11140863; continue; }
  pc = 0x11140747; continue;
 }
 0x11140747 => {
  { let v: u32 = cpu.r32(0x112cdd3cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x1114083d; continue; }
  pc = 0x11140755; continue;
 }
 0x11140755 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11140766; continue; }
  pc = 0x11140759; continue;
 }
 0x11140759 => {
  { cpu.sub32(cpu.r32(0x112cdd40u32), 0x1u32); }
  if cpu.zf { pc = 0x1114083d; continue; }
  pc = 0x11140766; continue;
 }
 0x11140766 => {
  { cpu.sub32(cpu.edx, 0xfcu32); }
  if cpu.zf { pc = 0x11140863; continue; }
  pc = 0x11140772; continue;
 }
 0x11140772 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x104u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  let t = cpu.r32(0x111530a4u32); cpu.push(0x11140786); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1114079d; continue; }
  pc = 0x1114078a; continue;
 }
 0x1114078a => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x11158b0cu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1114079b); f_11141b90(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114079d; continue;
 }
 0x1114079d => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  cpu.push(0x111407b0); f_1113d710(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x3cu32); }
  if (cpu.cf || cpu.zf) { pc = 0x111407e0; continue; }
  pc = 0x111407b7; continue;
 }
 0x111407b7 => {
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111407c3); f_1113d710(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffe5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x3bu32); cpu.eax = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v = 0x11158b08u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111407dd); f_1113a430(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x111407e0; continue;
 }
 0x111407e0 => {
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x11158aecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111407f1); f_11141b90(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111407fe); f_11141ba0(cpu);
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x11158ae8u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1114080f); f_11141ba0(cpu);
  { let v = cpu.r32(0x1118c25cu32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11140821); f_11141ba0(cpu);
  { let v = 0x12010u32; cpu.push(v); }
  { let v: u32 = 0xffffff60u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x11158ac0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11140837); f_11144041(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x11140863; continue;
 }
 0x1114083d => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x1118c25cu32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x11140850); f_1113d710(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  let t = cpu.r32(0x11153098u32); cpu.push(0x1114085c); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111530b8u32); cpu.push(0x11140863); cpu.call(t);
  pc = 0x11140863; continue;
 }
 0x11140863 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140870); }
 let mut pc: u32 = 0x11140870;
 loop { match pc {
 0x11140870 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x11140890; continue; }
  pc = 0x11140888; continue;
 }
 0x11140888 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x11140a08; continue; }
  pc = 0x11140890; continue;
 }
 0x11140890 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x111408ac; continue; }
  pc = 0x11140898; continue;
 }
 0x11140898 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x111408cc; continue; }
  pc = 0x111408a3; continue;
 }
 0x111408a3 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x111409b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x111408ac => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x111408c4; continue; }
  pc = 0x111408b8; continue;
 }
 0x111408b8 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x111408d0u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x111408c4 => {
  pc = cpu.r32(0x111409c8u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x111408cc => {
  pc = cpu.r32(0x1114094cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x111408e0 => {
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
  if cpu.cf { pc = 0x111408cc; continue; }
  pc = 0x11140900; continue;
 }
 0x11140900 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x111409b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1114090c => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x111408cc; continue; }
  pc = 0x11140926; continue;
 }
 0x11140926 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x111409b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140930 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x111408cc; continue; }
  pc = 0x11140940; continue;
 }
 0x11140940 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x111409b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1114096c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140974; continue;
 }
 0x11140974 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1114097c; continue;
 }
 0x1114097c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140984; continue;
 }
 0x11140984 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1114098c; continue;
 }
 0x1114098c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140994; continue;
 }
 0x11140994 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1114099c; continue;
 }
 0x1114099c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x111409af; continue;
 }
 0x111409af => {
  pc = cpu.r32(0x111409b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x111409c8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111409d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111409dc => {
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
 0x111409f0 => {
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
 0x11140a08 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x11140a3c; continue; }
  pc = 0x11140a18; continue;
 }
 0x11140a18 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140a30; continue; }
  pc = 0x11140a23; continue;
 }
 0x11140a23 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x11140b50u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140a30 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x11140b00u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11140a3c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.cf { pc = 0x11140a54; continue; }
  pc = 0x11140a48; continue;
 }
 0x11140a48 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x11140a58u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x11140a54 => {
  pc = cpu.r32(0x11140b50u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11140a68 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140a30; continue; }
  pc = 0x11140a7a; continue;
 }
 0x11140a7a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x11140b50u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140a88 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140a30; continue; }
  pc = 0x11140aa4; continue;
 }
 0x11140aa4 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x11140b50u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140ab0 => {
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
  if cpu.cf { pc = 0x11140a30; continue; }
  pc = 0x11140ad6; continue;
 }
 0x11140ad6 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x11140b50u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140b04 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b0c; continue;
 }
 0x11140b0c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b14; continue;
 }
 0x11140b14 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b1c; continue;
 }
 0x11140b1c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b24; continue;
 }
 0x11140b24 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b2c; continue;
 }
 0x11140b2c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b34; continue;
 }
 0x11140b34 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x11140b47; continue;
 }
 0x11140b47 => {
  pc = cpu.r32(0x11140b50u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140b60 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140b68 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140b78 => {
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
 0x11140b8c => {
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
pub fn f_111408d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111408d0); }
 let mut pc: u32 = 0x111408d0;
 loop { match pc {
 0x111408cc => {
  pc = cpu.r32(0x1114094cu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x111408d0 => {
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  {  }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 && !cpu.zf } { pc = 0x111408de; continue; }
  pc = 0x111408d6; continue;
 }
 0x111408d6 => {
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x9u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.ecx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111408de; continue;
 }
 0x111408de => {
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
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
  if cpu.cf { pc = 0x111408cc; continue; }
  pc = 0x11140900; continue;
 }
 0x11140900 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x111409b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1114096c => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140974; continue;
 }
 0x11140974 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1114097c; continue;
 }
 0x1114097c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140984; continue;
 }
 0x11140984 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1114098c; continue;
 }
 0x1114098c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140994; continue;
 }
 0x11140994 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x1114099c; continue;
 }
 0x1114099c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x111409af; continue;
 }
 0x111409af => {
  pc = cpu.r32(0x111409b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x111409c8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111409d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111409dc => {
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
 0x111409f0 => {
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
pub fn f_1114094c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114094c); }
 let mut pc: u32 = 0x1114094c;
 loop { match pc {
 0x1114094c => {
  { cpu.scas(4, 0); }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v = cpu.flags(); cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let a = cpu.esp; let b = cpu.eax; { let v: u32 = b; cpu.esp = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u16 = 0x2bu16; cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.ecx as u8)); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if (cpu.sf != cpu.of) { pc = 0x1114096b; continue; }
  pc = 0x11140962; continue;
 }
 0x11140962 => {
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1114096f; continue; }
  pc = 0x11140966; continue;
 }
 0x11140966 => {
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.unimplemented(0x11140968, "Insb");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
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
  pc = cpu.r32(0x111409b8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x1114096b => {
  { let v: u32 = cpu.adc32(cpu.r32(0x89e48e44u32.wrapping_add(cpu.ebx)), cpu.ecx); cpu.w32(0x89e48e44u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  cpu.call(0x11140972); return;
 }
 0x1114096f => {
  cpu.unimplemented(0x1114096f, "In");
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  cpu.call(0x11140972); return;
 }
 0x111409c8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111409d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111409dc => {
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
 0x111409f0 => {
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
pub fn f_111409b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111409b8); }
 let mut pc: u32 = 0x111409b8;
 loop { match pc {
 0x111409b8 => {
  cpu.unimplemented(0x111409b8, "Enter");
  { let v: u8 = cpu.ror8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 1u32); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.st(0) * cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140a58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140a58); }
 let mut pc: u32 = 0x11140a58;
 loop { match pc {
 0x11140a30 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x11140b00u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11140a58 => {
  { let v: u32 = cpu.edx | cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edx = v; }
  {  }
  { let v = 0x8811140au32; cpu.push(v); }
  { let v: u8 = cpu.or8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = 0xau8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140a30; continue; }
  pc = 0x11140a7a; continue;
 }
 0x11140a7a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x11140b50u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140b04 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b0c; continue;
 }
 0x11140b0c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b14; continue;
 }
 0x11140b14 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b1c; continue;
 }
 0x11140b1c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b24; continue;
 }
 0x11140b24 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b2c; continue;
 }
 0x11140b2c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140b34; continue;
 }
 0x11140b34 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x11140b47; continue;
 }
 0x11140b47 => {
  pc = cpu.r32(0x11140b50u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140b60 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140b68 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140b78 => {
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
 0x11140b8c => {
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
pub fn f_11140b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140b00); }
 let mut pc: u32 = 0x11140b00;
 loop { match pc {
 0x11140b00 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.edx | cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edx = v; }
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
  pc = cpu.r32(0x11140b50u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140b60 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140b68 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140b78 => {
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
 0x11140b8c => {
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
pub fn f_11140b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140b50); }
 let mut pc: u32 = 0x11140b50;
 loop { match pc {
 0x11140b50 => {
  { cpu.pushad(); }
  { let v: u32 = cpu.edx | cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edx = v; }
  { let v = 0x7811140bu32; cpu.push(v); }
  { let v: u32 = cpu.or32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)))); cpu.edx = v; }
  { let v: u16 = 0x2bu16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140ba5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140ba5); }
 let mut pc: u32 = 0x11140ba5;
 loop { match pc {
 0x11140ba5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x111530bcu32); cpu.push(0x11140bb7); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11140bbd; continue; }
  pc = 0x11140bbb; continue;
 }
 0x11140bbb => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x11140bbd; continue;
 }
 0x11140bbd => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140bc1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140bc1); }
 let mut pc: u32 = 0x11140bc1;
 loop { match pc {
 0x11140bc1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x1115307cu32); cpu.push(0x11140bd3); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11140bd9; continue; }
  pc = 0x11140bd7; continue;
 }
 0x11140bd7 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x11140bd9; continue;
 }
 0x11140bd9 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140bdd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140bdd); }
 let mut pc: u32 = 0x11140bdd;
 loop { match pc {
 0x11140bdd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  let t = cpu.r32(0x111530c0u32); cpu.push(0x11140beb); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11140bf1; continue; }
  pc = 0x11140bef; continue;
 }
 0x11140bef => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x11140bf1; continue;
 }
 0x11140bf1 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140c00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140c00); }
 let mut pc: u32 = 0x11140c00;
 loop { match pc {
 0x11140c00 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x11140c20; continue; }
  pc = 0x11140c18; continue;
 }
 0x11140c18 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.cf { pc = 0x11140d98; continue; }
  pc = 0x11140c20; continue;
 }
 0x11140c20 => {
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x11140c3c; continue; }
  pc = 0x11140c28; continue;
 }
 0x11140c28 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140c5c; continue; }
  pc = 0x11140c33; continue;
 }
 0x11140c33 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x11140d48u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140c3c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x11140c54; continue; }
  pc = 0x11140c48; continue;
 }
 0x11140c48 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x11140c60u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x11140c54 => {
  pc = cpu.r32(0x11140d58u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11140c5c => {
  pc = cpu.r32(0x11140cdcu32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11140c70 => {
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
  if cpu.cf { pc = 0x11140c5c; continue; }
  pc = 0x11140c90; continue;
 }
 0x11140c90 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x11140d48u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140c9c => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140c5c; continue; }
  pc = 0x11140cb6; continue;
 }
 0x11140cb6 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x11140d48u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140cc0 => {
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140c5c; continue; }
  pc = 0x11140cd0; continue;
 }
 0x11140cd0 => {
  { cpu.movs(4, true); }
  pc = cpu.r32(0x11140d48u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140cfc => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140d04; continue;
 }
 0x11140d04 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140d0c; continue;
 }
 0x11140d0c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140d14; continue;
 }
 0x11140d14 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140d1c; continue;
 }
 0x11140d1c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140d24; continue;
 }
 0x11140d24 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140d2c; continue;
 }
 0x11140d2c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x11140d3f; continue;
 }
 0x11140d3f => {
  pc = cpu.r32(0x11140d48u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140d58 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140d60 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140d6c => {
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
 0x11140d80 => {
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
 0x11140d98 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x3u32); }
  if !cpu.zf { pc = 0x11140dcc; continue; }
  pc = 0x11140da8; continue;
 }
 0x11140da8 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140dc0; continue; }
  pc = 0x11140db3; continue;
 }
 0x11140db3 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x11140ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140dc0 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x11140e90u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11140dcc => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x4u32); }
  if cpu.cf { pc = 0x11140de4; continue; }
  pc = 0x11140dd8; continue;
 }
 0x11140dd8 => {
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = cpu.r32(0x11140de8u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x11140de4 => {
  pc = cpu.r32(0x11140ee0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11140df8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140dc0; continue; }
  pc = 0x11140e0a; continue;
 }
 0x11140e0a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x11140ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140e18 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x2u32); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140dc0; continue; }
  pc = 0x11140e34; continue;
 }
 0x11140e34 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x11140ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140e40 => {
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
  if cpu.cf { pc = 0x11140dc0; continue; }
  pc = 0x11140e66; continue;
 }
 0x11140e66 => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x11140ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140e94 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140e9c; continue;
 }
 0x11140e9c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140ea4; continue;
 }
 0x11140ea4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140eac; continue;
 }
 0x11140eac => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140eb4; continue;
 }
 0x11140eb4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140ebc; continue;
 }
 0x11140ebc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140ec4; continue;
 }
 0x11140ec4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x11140ed7; continue;
 }
 0x11140ed7 => {
  pc = cpu.r32(0x11140ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140ef0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140ef8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140f08 => {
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
 0x11140f1c => {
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
pub fn f_11140c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140c60); }
 let mut pc: u32 = 0x11140c60;
 loop { match pc {
 0x11140c60 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x14u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x11140c70u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x11140c70u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.flags(); cpu.push(v); }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x14u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x14u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ror32(cpu.r32(0x8a078806u32.wrapping_add(cpu.edx)), 1u32); cpu.w32(0x8a078806u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x468a0147u32.wrapping_add(cpu.eax)).wrapping_add(cpu.ecx); cpu.w32(0x468a0147u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8((cpu.eax as u8), (cpu.ecx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.call(0x135b9487); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140cdc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140cdc); }
 let mut pc: u32 = 0x11140cdc;
 loop { match pc {
 0x11140cdc => {
  cpu.unimplemented(0x11140cdc, "Aas");
  { let v: u32 = cpu.or32(cpu.eax, 0xd2c1114u32); cpu.eax = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.and8((cpu.eax as u8), 0xdu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0xdu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0xdu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0xdu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0xdu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.df = false; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x14u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x89e48e44u32.wrapping_add(cpu.ebx)), cpu.ecx); cpu.w32(0x89e48e44u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  cpu.call(0x11140d02); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140d48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140d48); }
 let mut pc: u32 = 0x11140d48;
 loop { match pc {
 0x11140d48 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xd601114u32); cpu.eax = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.unimplemented(0x11140d50, "Insb");
  { let v: u32 = cpu.or32(cpu.eax, 0xd801114u32); cpu.eax = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140de8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140de8); }
 let mut pc: u32 = 0x11140de8;
 loop { match pc {
 0x11140dc0 => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = cpu.r32(0x11140e90u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11140de8 => {
  { cpu.push(0x2b); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  { cpu.cf = false; }
  { let v: u32 = cpu.or32(cpu.eax, 0xe181114u32); cpu.eax = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.push(0x2b); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if cpu.cf { pc = 0x11140dc0; continue; }
  pc = 0x11140e0a; continue;
 }
 0x11140e0a => {
  { cpu.df = true; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = cpu.r32(0x11140ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140e94 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140e9c; continue;
 }
 0x11140e9c => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140ea4; continue;
 }
 0x11140ea4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140eac; continue;
 }
 0x11140eac => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140eb4; continue;
 }
 0x11140eb4 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140ebc; continue;
 }
 0x11140ebc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  pc = 0x11140ec4; continue;
 }
 0x11140ec4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.eax); cpu.edi = v; }
  pc = 0x11140ed7; continue;
 }
 0x11140ed7 => {
  pc = cpu.r32(0x11140ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140ef0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140ef8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140f08 => {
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
 0x11140f1c => {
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
pub fn f_11140e90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140e90); }
 let mut pc: u32 = 0x11140e90;
 loop { match pc {
 0x11140e90 => {
  { let at = cpu.ebx.wrapping_add(cpu.eax & 0xff); cpu.eax = (cpu.eax & 0xffffff00) | cpu.r8(at) as u32; }
  { cpu.push(0x2b); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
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
  pc = cpu.r32(0x11140ee0u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11140ef0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140ef8 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140f08 => {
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
 0x11140f1c => {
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
pub fn f_11140f35(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140f35); }
 let mut pc: u32 = 0x11140f35;
 loop { match pc {
 0x11140f35 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x11140f55; continue; }
  pc = 0x11140f48; continue;
 }
 0x11140f48 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11140f4f; continue; }
  pc = 0x11140f4c; continue;
 }
 0x11140f4c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11140f4f; continue;
 }
 0x11140f4f => {
  { let v: u32 = cpu.esi.wrapping_add(0xfu32); cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xfffffff0u32; cpu.esi = v; }
  pc = 0x11140f55; continue;
 }
 0x11140f55 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xffffffe0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11140f96; continue; }
  pc = 0x11140f5c; continue;
 }
 0x11140f5c => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x1118c08cu32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11140f81; continue; }
  pc = 0x11140f64; continue;
 }
 0x11140f64 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x11140f6b); f_1113ea39(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11140f71); f_1113ee43(cpu);
  { let v = 0x9u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x11140f7a); f_1113ea9a(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x11140fac; continue; }
  pc = 0x11140f81; continue;
 }
 0x11140f81 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.r32(0x112ce904u32); cpu.push(v); }
  let t = cpu.r32(0x11153004u32); cpu.push(0x11140f90); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x11140fb8; continue; }
  pc = 0x11140f96; continue;
 }
 0x11140f96 => {
  { cpu.sub32(cpu.r32(0x112cdd94u32), 0x0u32); }
  if cpu.zf { pc = 0x11140fb8; continue; }
  pc = 0x11140f9f; continue;
 }
 0x11140f9f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11140fa5); f_1113e8d8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x11140fbe; continue; }
  pc = 0x11140faa; continue;
 }
 0x11140faa => {
  pc = 0x11140f55; continue;
 }
 0x11140fac => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11140fb5); f_11141c80(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x11140fb8; continue;
 }
 0x11140fb8 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x11140fba; continue;
 }
 0x11140fba => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11140fbe => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11140fba; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11140fd9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11140fd9); }
 let mut pc: u32 = 0x11140fd9;
 loop { match pc {
 0x11140fd9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x112ce8e0u32)); }
  if !cpu.cf { pc = 0x11141026; continue; }
  pc = 0x11140fe6; continue;
 }
 0x11140fe6 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x11141026; continue; }
  pc = 0x11141001; continue;
 }
 0x11141001 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11141008); f_111428fc(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11141016); f_1114103e(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x1114101e); f_1114295b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141026 => {
  cpu.push(0x1114102b); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11141036); f_1114260f(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114103e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114103e); }
 let mut pc: u32 = 0x1114103e;
 loop { match pc {
 0x1114103e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1114104a); f_111428ba(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1114105d; continue; }
  pc = 0x11141050; continue;
 }
 0x11141050 => {
  cpu.push(0x11141055); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1114108a; continue;
 }
 0x1114105d => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111530c4u32); cpu.push(0x1114106e); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1114107d; continue; }
  pc = 0x11141075; continue;
 }
 0x11141075 => {
  let t = cpu.r32(0x1115304cu32); cpu.push(0x1114107b); cpu.call(t);
  pc = 0x1114107f; continue;
 }
 0x1114107d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1114107f; continue;
 }
 0x1114107f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1114108f; continue; }
  pc = 0x11141083; continue;
 }
 0x11141083 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11141089); f_11142593(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114108a; continue;
 }
 0x1114108a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x111410ae; continue;
 }
 0x1114108f => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0x1fu32; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0xfdu8); cpu.w8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x111410ae; continue;
 }
 0x111410ae => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111410b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111410b1); }
 let mut pc: u32 = 0x111410b1;
 loop { match pc {
 0x111410b1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x112ce8e0u32)); }
  if !cpu.cf { pc = 0x111410fe; continue; }
  pc = 0x111410be; continue;
 }
 0x111410be => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x111410fe; continue; }
  pc = 0x111410d9; continue;
 }
 0x111410d9 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111410e0); f_111428fc(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111410ee); f_11141116(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x111410f6); f_1114295b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111410fe => {
  cpu.push(0x11141103); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1114110e); f_1114260f(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141116(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141116); }
 let mut pc: u32 = 0x11141116;
 loop { match pc {
 0x11141116 => {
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
  if !cpu.zf { pc = 0x11141136; continue; }
  pc = 0x1114112f; continue;
 }
 0x1114112f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1114129c; continue;
 }
 0x11141136 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x112ce7e0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x20u8); }
  if cpu.zf { pc = 0x11141166; continue; }
  pc = 0x11141158; continue;
 }
 0x11141158 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11141163); f_1114103e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11141166; continue;
 }
 0x11141166 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x80u8); }
  if cpu.zf { pc = 0x11141235; continue; }
  pc = 0x11141174; continue;
 }
 0x11141174 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x11141270; continue; }
  pc = 0x11141186; continue;
 }
 0x11141186 => {
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  pc = 0x1114118c; continue;
 }
 0x1114118c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x111411c0; continue; }
  pc = 0x11141197; continue;
 }
 0x11141197 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if !cpu.zf { pc = 0x111411ab; continue; }
  pc = 0x111411a4; continue;
 }
 0x111411a4 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x111411ab; continue;
 }
 0x111411ab => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x400u32); }
  if (cpu.sf != cpu.of) { pc = 0x1114118c; continue; }
  pc = 0x111411c0; continue;
 }
 0x111411c0 => {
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
  let t = cpu.r32(0x111530b8u32); cpu.push(0x111411e3); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1114122a; continue; }
  pc = 0x111411e7; continue;
 }
 0x111411e7 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x111411fc; continue; }
  pc = 0x111411f1; continue;
 }
 0x111411f1 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if cpu.cf { pc = 0x11141186; continue; }
  pc = 0x111411fc; continue;
 }
 0x111411fc => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x111411fe; continue;
 }
 0x111411fe => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x11141299; continue; }
  pc = 0x11141209; continue;
 }
 0x11141209 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if cpu.zf { pc = 0x11141270; continue; }
  pc = 0x1114120e; continue;
 }
 0x1114120e => {
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  if !cpu.zf { pc = 0x11141262; continue; }
  pc = 0x11141216; continue;
 }
 0x11141216 => {
  cpu.push(0x1114121b); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11141226); f_1114260f(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1114126b; continue;
 }
 0x1114122a => {
  let t = cpu.r32(0x1115304cu32); cpu.push(0x11141230); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111411fc; continue;
 }
 0x11141235 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  let t = cpu.r32(0x111530b8u32); cpu.push(0x11141248); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11141257; continue; }
  pc = 0x1114124c; continue;
 }
 0x1114124c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111411fe; continue;
 }
 0x11141257 => {
  let t = cpu.r32(0x1115304cu32); cpu.push(0x1114125d); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111411fe; continue;
 }
 0x11141262 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1114126a); f_11142593(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114126b; continue;
 }
 0x1114126b => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1114129c; continue;
 }
 0x11141270 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x40u8); }
  if cpu.zf { pc = 0x11141285; continue; }
  pc = 0x11141279; continue;
 }
 0x11141279 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x1au8); }
  if cpu.zf { pc = 0x1114112f; continue; }
  pc = 0x11141285; continue;
 }
 0x11141285 => {
  cpu.push(0x1114128a); f_11142606(cpu);
  { let v: u32 = 0x1cu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11141295); f_1114260f(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1114126b; continue;
 }
 0x11141299 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x1114129c; continue;
 }
 0x1114129c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111412a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111412a1); }
 let mut pc: u32 = 0x111412a1;
 loop { match pc {
 0x111412a1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x112cdd88u32)); cpu.w32(0x112cdd88u32, v); }
  { let v = 0x1000u32; cpu.push(v); }
  cpu.push(0x111412b1); f_1113a34d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  if cpu.zf { pc = 0x111412ca; continue; }
  pc = 0x111412bd; continue;
 }
 0x111412bd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x8u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1000u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111412db; continue;
 }
 0x111412ca => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)) | 0x4u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x2u32; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111412db; continue;
 }
 0x111412db => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x0u32); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111412e5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111412e5); }
 let mut pc: u32 = 0x111412e5;
 loop { match pc {
 0x111412e5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x112ce8e0u32)); }
  if cpu.cf { pc = 0x111412f4; continue; }
  pc = 0x111412f1; continue;
 }
 0x111412f1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111412f4 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x40u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114130e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114130e); }
 let mut pc: u32 = 0x1114130e;
 loop { match pc {
 0x1114130e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x112ce8e8u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x11153014u32); cpu.push(0x11141320); cpu.call(t);
  { let v: u32 = cpu.r32(0x11153010u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x112ce8e4u32), cpu.ebx); }
  if cpu.zf { pc = 0x1114133e; continue; }
  pc = 0x11141330; continue;
 }
 0x11141330 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11141333); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x1114133a); f_1113ea39(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x1114133e; continue;
 }
 0x1114133e => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11141349); f_11141367(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x1114135c; continue; }
  pc = 0x11141352; continue;
 }
 0x11141352 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x11141359); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114135f; continue;
 }
 0x1114135c => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x1114135f); cpu.call(t);
  pc = 0x1114135f; continue;
 }
 0x1114135f => {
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
pub fn f_11141367(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141367); }
 let mut pc: u32 = 0x11141367;
 loop { match pc {
 0x11141367 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11141373; continue; }
  pc = 0x11141371; continue;
 }
 0x11141371 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141373 => {
  { cpu.sub32(cpu.r32(0x112cde18u32), 0x0u32); }
  if !cpu.zf { pc = 0x1114138e; continue; }
  pc = 0x1114137c; continue;
 }
 0x1114137c => {
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), 0xffu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x111413c0; continue; }
  pc = 0x11141387; continue;
 }
 0x11141387 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1114138e => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x1118bc1cu32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x220u32; cpu.push(v); }
  { let v = cpu.r32(0x112cde28u32); cpu.push(v); }
  let t = cpu.r32(0x11153084u32); cpu.push(0x111413b6); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111413c0; continue; }
  pc = 0x111413ba; continue;
 }
 0x111413ba => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x111413ce; continue; }
  pc = 0x111413c0; continue;
 }
 0x111413c0 => {
  cpu.push(0x111413c5); f_11142606(cpu);
  { let v: u32 = 0x2au32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x111413ce; continue;
 }
 0x111413ce => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111413d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111413d0); }
 let mut pc: u32 = 0x111413d0;
 loop { match pc {
 0x111413d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x111413f2; continue; }
  pc = 0x111413da; continue;
 }
 0x111413da => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x11141433; continue;
 }
 0x111413f2 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x11141400; continue;
 }
 0x11141400 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11141400; continue; }
  pc = 0x1114140c; continue;
 }
 0x1114140c => {
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  if cpu.cf { pc = 0x1114142e; continue; }
  pc = 0x11141420; continue;
 }
 0x11141420 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x10u32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1114142e; continue; }
  pc = 0x11141426; continue;
 }
 0x11141426 => {
  if cpu.cf { pc = 0x1114142f; continue; }
  pc = 0x11141428; continue;
 }
 0x11141428 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x1114142f; continue; }
  pc = 0x1114142e; continue;
 }
 0x1114142e => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x1114142f; continue;
 }
 0x1114142f => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11141433; continue;
 }
 0x11141433 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141440); }
 let mut pc: u32 = 0x11141440;
 loop { match pc {
 0x11141440 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11141461; continue; }
  pc = 0x11141449; continue;
 }
 0x11141449 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  pc = 0x111414b1; continue;
 }
 0x11141461 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x1114146f; continue;
 }
 0x1114146f => {
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1114146f; continue; }
  pc = 0x1114147b; continue;
 }
 0x1114147b => {
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let a = cpu.ecx; let b = cpu.eax; { let v: u32 = b; cpu.ecx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.ecx); cpu.edx = v; }
  if cpu.cf { pc = 0x1114149a; continue; }
  pc = 0x1114148c; continue;
 }
 0x1114148c => {
  { cpu.sub32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1114149a; continue; }
  pc = 0x11141492; continue;
 }
 0x11141492 => {
  if cpu.cf { pc = 0x111414a2; continue; }
  pc = 0x11141494; continue;
 }
 0x11141494 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x111414a2; continue; }
  pc = 0x1114149a; continue;
 }
 0x1114149a => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.r32(0x14u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  pc = 0x111414a2; continue;
 }
 0x111414a2 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.edx, 0x0u32); cpu.edx = v; }
  pc = 0x111414b1; continue;
 }
 0x111414b1 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(20);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111414b5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111414b5); }
 let mut pc: u32 = 0x111414b5;
 loop { match pc {
 0x111414b5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x111414c6); f_11141500(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi & cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.esi, cpu.eax); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111414dd); f_11141592(cpu);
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
pub fn f_111414ea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111414ea); }
 let mut pc: u32 = 0x111414ea;
 loop { match pc {
 0x111414ea => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xfff7ffffu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x111414fd); f_111414b5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141500); }
 let mut pc: u32 = 0x11141500;
 loop { match pc {
 0x11141500 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  { let v = cpu.edi; cpu.push(v); }
  if cpu.zf { pc = 0x11141511; continue; }
  pc = 0x1114150e; continue;
 }
 0x1114150e => {
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x11141511; continue;
 }
 0x11141511 => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x11141518; continue; }
  pc = 0x11141516; continue;
 }
 0x11141516 => {
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11141518; continue;
 }
 0x11141518 => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x1114151f; continue; }
  pc = 0x1114151d; continue;
 }
 0x1114151d => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1114151f; continue;
 }
 0x1114151f => {
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x11141526; continue; }
  pc = 0x11141524; continue;
 }
 0x11141524 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11141526; continue;
 }
 0x11141526 => {
  { cpu.and8((cpu.ebx as u8), 0x20u8); }
  if cpu.zf { pc = 0x1114152d; continue; }
  pc = 0x1114152b; continue;
 }
 0x1114152b => {
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1114152d; continue;
 }
 0x1114152d => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x11141537; continue; }
  pc = 0x11141532; continue;
 }
 0x11141532 => {
  { let v: u32 = cpu.eax | 0x80000u32; cpu.eax = v; }
  pc = 0x11141537; continue;
 }
 0x11141537 => {
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0xc00u32; cpu.esi = v; }
  { let v: u32 = 0x300u32; cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = 0x200u32; cpu.ebp = v; }
  if cpu.zf { pc = 0x1114156f; continue; }
  pc = 0x11141550; continue;
 }
 0x11141550 => {
  { cpu.sub32(cpu.edx, 0x400u32); }
  if cpu.zf { pc = 0x1114156c; continue; }
  pc = 0x11141558; continue;
 }
 0x11141558 => {
  { cpu.sub32(cpu.edx, 0x800u32); }
  if cpu.zf { pc = 0x11141568; continue; }
  pc = 0x11141560; continue;
 }
 0x11141560 => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.zf { pc = 0x1114156f; continue; }
  pc = 0x11141564; continue;
 }
 0x11141564 => {
  { let v: u32 = cpu.eax | cpu.edi; cpu.eax = v; }
  pc = 0x1114156f; continue;
 }
 0x11141568 => {
  { let v: u32 = cpu.eax | cpu.ebp; cpu.eax = v; }
  pc = 0x1114156f; continue;
 }
 0x1114156c => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1114156f; continue;
 }
 0x1114156f => {
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if cpu.zf { pc = 0x1114157f; continue; }
  pc = 0x11141574; continue;
 }
 0x11141574 => {
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if !cpu.zf { pc = 0x11141584; continue; }
  pc = 0x11141578; continue;
 }
 0x11141578 => {
  { let v: u32 = cpu.eax | 0x10000u32; cpu.eax = v; }
  pc = 0x11141584; continue;
 }
 0x1114157f => {
  { let v: u32 = cpu.eax | 0x20000u32; cpu.eax = v; }
  pc = 0x11141584; continue;
 }
 0x11141584 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x10u8); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x11141591; continue; }
  pc = 0x1114158c; continue;
 }
 0x1114158c => {
  { let v: u32 = cpu.or32(cpu.eax, 0x40000u32); cpu.eax = v; }
  pc = 0x11141591; continue;
 }
 0x11141591 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141592(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141592); }
 let mut pc: u32 = 0x11141592;
 loop { match pc {
 0x11141592 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x111415a2; continue; }
  pc = 0x1114159f; continue;
 }
 0x1114159f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x111415a2; continue;
 }
 0x111415a2 => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x111415a9; continue; }
  pc = 0x111415a7; continue;
 }
 0x111415a7 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x111415a9; continue;
 }
 0x111415a9 => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x111415b0; continue; }
  pc = 0x111415ae; continue;
 }
 0x111415ae => {
  { let v: u8 = (cpu.eax as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x111415b0; continue;
 }
 0x111415b0 => {
  { cpu.and8((cpu.ebx as u8), 0x2u8); }
  if cpu.zf { pc = 0x111415b7; continue; }
  pc = 0x111415b5; continue;
 }
 0x111415b5 => {
  { let v: u8 = (cpu.eax as u8) | 0x10u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x111415b7; continue;
 }
 0x111415b7 => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if cpu.zf { pc = 0x111415be; continue; }
  pc = 0x111415bc; continue;
 }
 0x111415bc => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x111415be; continue;
 }
 0x111415be => {
  { cpu.and32(cpu.ebx, 0x80000u32); }
  if cpu.zf { pc = 0x111415c8; continue; }
  pc = 0x111415c6; continue;
 }
 0x111415c6 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x111415c8; continue;
 }
 0x111415c8 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x300u32; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0x200u32; cpu.esi = v; }
  if cpu.zf { pc = 0x111415f5; continue; }
  pc = 0x111415d8; continue;
 }
 0x111415d8 => {
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if cpu.zf { pc = 0x111415f2; continue; }
  pc = 0x111415e0; continue;
 }
 0x111415e0 => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x111415ed; continue; }
  pc = 0x111415e4; continue;
 }
 0x111415e4 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x111415f5; continue; }
  pc = 0x111415e8; continue;
 }
 0x111415e8 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0xcu8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x111415f5; continue;
 }
 0x111415ed => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x8u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x111415f5; continue;
 }
 0x111415f2 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x111415f5; continue;
 }
 0x111415f5 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x30000u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1114160b; continue; }
  pc = 0x111415ff; continue;
 }
 0x111415ff => {
  { cpu.sub32(cpu.ecx, 0x10000u32); }
  if !cpu.zf { pc = 0x1114160d; continue; }
  pc = 0x11141607; continue;
 }
 0x11141607 => {
  { let v: u32 = cpu.eax | cpu.esi; cpu.eax = v; }
  pc = 0x1114160d; continue;
 }
 0x1114160b => {
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  pc = 0x1114160d; continue;
 }
 0x1114160d => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.and32(cpu.ebx, 0x40000u32); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  if cpu.zf { pc = 0x1114161a; continue; }
  pc = 0x11141617; continue;
 }
 0x11141617 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), 0x10u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1114161a; continue;
 }
 0x1114161a => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114161b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114161b); }
 let mut pc: u32 = 0x1114161b;
 loop { match pc {
 0x1114161b => {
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
  if !cpu.zf { pc = 0x11141660; continue; }
  pc = 0x11141644; continue;
 }
 0x11141644 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x1114165b; continue; }
  pc = 0x1114164a; continue;
 }
 0x1114164a => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  pc = 0x1114164d; continue;
 }
 0x1114164d => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x11141660; continue; }
  pc = 0x11141652; continue;
 }
 0x11141652 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x1114164d; continue; }
  pc = 0x1114165b; continue;
 }
 0x1114165b => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141660 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141664(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141664); }
 let mut pc: u32 = 0x11141664;
 loop { match pc {
 0x11141664 => {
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
  cpu.push(0x11141694); f_11144289(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if cpu.sf { pc = 0x111416b6; continue; }
  pc = 0x1114169a; continue;
 }
 0x1114169a => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x1114169d; continue;
 }
 0x1114169d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111416b6; continue; }
  pc = 0x111416a1; continue;
 }
 0x111416a1 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  cpu.push(0x111416ab); f_11144289(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x4u32); cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1114169d; continue; }
  pc = 0x111416b6; continue;
 }
 0x111416b6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111416ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111416ba); }
 let mut pc: u32 = 0x111416ba;
 loop { match pc {
 0x111416ba => {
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
  if cpu.zf { pc = 0x1114171e; continue; }
  pc = 0x111416fd; continue;
 }
 0x111416fd => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11141707); f_1114161b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x1114171b; continue; }
  pc = 0x1114170d; continue;
 }
 0x1114170d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11141716); f_11141664(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114171b; continue;
 }
 0x1114171b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1114171e; continue;
 }
 0x1114171e => {
  { let v: u32 = cpu.edx | 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x1114173e; continue; }
  pc = 0x11141732; continue;
 }
 0x11141732 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { cpu.stos(4, true); }
  pc = 0x1114173e; continue;
 }
 0x1114173e => {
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
pub fn f_11141746(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141746); }
 let mut pc: u32 = 0x11141746;
 loop { match pc {
 0x11141746 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x11141754; continue;
 }
 0x11141754 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.add32(cpu.eax, 0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x11141754; continue; }
  pc = 0x1114175f; continue;
 }
 0x1114175f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141761(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141761); }
 let mut pc: u32 = 0x11141761;
 loop { match pc {
 0x11141761 => {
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
pub fn f_1114176d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114176d); }
 let mut pc: u32 = 0x1114176d;
 loop { match pc {
 0x1114176d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11141773; continue;
 }
 0x11141773 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x11141785; continue; }
  pc = 0x11141778; continue;
 }
 0x11141778 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x11141773; continue; }
  pc = 0x11141781; continue;
 }
 0x11141781 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141785 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141788(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141788); }
 let mut pc: u32 = 0x11141788;
 loop { match pc {
 0x11141788 => {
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
  pc = 0x111417be; continue;
 }
 0x111417be => {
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
  if !cpu.zf { pc = 0x111417be; continue; }
  pc = 0x111417e2; continue;
 }
 0x111417e2 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  pc = 0x111417f0; continue;
 }
 0x111417f0 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x11141803; continue; }
  pc = 0x111417f4; continue;
 }
 0x111417f4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x1114180a; continue;
 }
 0x11141803 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x1114180a; continue;
 }
 0x1114180a => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x4u32); cpu.ecx = v; }
  if !cpu.sf { pc = 0x111417f0; continue; }
  pc = 0x11141810; continue;
 }
 0x11141810 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141815(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141815); }
 let mut pc: u32 = 0x11141815;
 loop { match pc {
 0x11141815 => {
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
  if !cpu.zf { pc = 0x11141882; continue; }
  pc = 0x1114185c; continue;
 }
 0x1114185c => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11141867); f_1114176d(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11141941; continue; }
  pc = 0x11141870; continue;
 }
 0x11141870 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11141879); f_11141761(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114187a; continue;
 }
 0x1114187a => {
  { let v = 0x2u32; cpu.push(v); }
  pc = 0x1114187c; continue;
 }
 0x1114187c => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x11141943; continue;
 }
 0x11141882 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1114188f); f_11141746(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1114189b); f_111416ba(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111418a3; continue; }
  pc = 0x111418a2; continue;
 }
 0x111418a2 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x111418a3; continue;
 }
 0x111418a3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.edi))); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x111418bb; continue; }
  pc = 0x111418af; continue;
 }
 0x111418af => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111418b8); f_11141761(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x111418f7; continue;
 }
 0x111418bb => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x111418fe; continue; }
  pc = 0x111418bf; continue;
 }
 0x111418bf => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111418d0); f_11141746(cpu);
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111418da); f_11141788(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111418e6); f_111416ba(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111418f4); f_11141788(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  pc = 0x111418f7; continue;
 }
 0x111418f7 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1114187a; continue;
 }
 0x111418fe => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.edi))); }
  if (cpu.sf != cpu.of) { pc = 0x1114192a; continue; }
  pc = 0x11141902; continue;
 }
 0x11141902 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1114190b); f_11141761(cpu);
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1114191b); f_11141788(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x1114187c; continue;
 }
 0x1114192a => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)) & 0x7fu8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  cpu.push(0x1114193f); f_11141788(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11141941; continue;
 }
 0x11141941 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11141943; continue;
 }
 0x11141943 => {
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
  if !cpu.zf { pc = 0x11141972; continue; }
  pc = 0x11141965; continue;
 }
 0x11141965 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1114197c; continue;
 }
 0x11141972 => {
  { cpu.sub32(cpu.edi, 0x20u32); }
  if !cpu.zf { pc = 0x1114197c; continue; }
  pc = 0x11141977; continue;
 }
 0x11141977 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1114197c; continue;
 }
 0x1114197c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141981(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141981); }
 let mut pc: u32 = 0x11141981;
 loop { match pc {
 0x11141981 => {
  { let v = 0x1118c380u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x11141993); f_11141815(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141997(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141997); }
 let mut pc: u32 = 0x11141997;
 loop { match pc {
 0x11141997 => {
  { let v = 0x1118c398u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x111419a9); f_11141815(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111419ad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111419ad); }
 let mut pc: u32 = 0x111419ad;
 loop { match pc {
 0x111419ad => {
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
  cpu.push(0x111419c9); f_111420c2(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111419d5); f_11141981(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111419da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111419da); }
 let mut pc: u32 = 0x111419da;
 loop { match pc {
 0x111419da => {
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
  cpu.push(0x111419f6); f_111420c2(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11141a02); f_11141997(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141a07(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141a07); }
 let mut pc: u32 = 0x11141a07;
 loop { match pc {
 0x11141a07 => {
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
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11141a44; continue; }
  pc = 0x11141a25; continue;
 }
 0x11141a25 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x11141a2a; continue;
 }
 0x11141a2a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11141a36; continue; }
  pc = 0x11141a30; continue;
 }
 0x11141a30 => {
  { let v: u32 = (cpu.edx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x11141a39; continue;
 }
 0x11141a36 => {
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x11141a39; continue;
 }
 0x11141a39 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x11141a2a; continue; }
  pc = 0x11141a41; continue;
 }
 0x11141a41 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x11141a44; continue;
 }
 0x11141a44 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x11141a5d; continue; }
  pc = 0x11141a4b; continue;
 }
 0x11141a4b => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x35u8); }
  if (cpu.sf != cpu.of) { pc = 0x11141a5d; continue; }
  pc = 0x11141a50; continue;
 }
 0x11141a50 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x39u8); }
  if !cpu.zf { pc = 0x11141a5b; continue; }
  pc = 0x11141a56; continue;
 }
 0x11141a56 => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11141a50; continue;
 }
 0x11141a5b => {
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11141a5d; continue;
 }
 0x11141a5d => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x31u8); }
  if !cpu.zf { pc = 0x11141a67; continue; }
  pc = 0x11141a62; continue;
 }
 0x11141a62 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.edx))); cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x11141a79; continue;
 }
 0x11141a67 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11141a6d); f_1113d710(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11141a76); f_11140c00(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x11141a79; continue;
 }
 0x11141a79 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141a7e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141a7e); }
 let mut pc: u32 = 0x11141a7e;
 loop { match pc {
 0x11141a7e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11141a93); f_11141ada(cpu);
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
  cpu.push(0x11141aae); f_1114442a(cpu);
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
  cpu.push(0x11141ace); f_11141b90(cpu);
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
pub fn f_11141ada(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141ada); }
 let mut pc: u32 = 0x11141ada;
 loop { match pc {
 0x11141ada => {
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
  if cpu.zf { pc = 0x11141b28; continue; }
  pc = 0x11141b15; continue;
 }
 0x11141b15 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x11141b21; continue; }
  pc = 0x11141b19; continue;
 }
 0x11141b19 => {
  { let v: u32 = 0x3c00u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x11141b49; continue;
 }
 0x11141b21 => {
  { let v: u32 = 0x7fffu32; cpu.edi = v; }
  pc = 0x11141b49; continue;
 }
 0x11141b28 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x11141b40; continue; }
  pc = 0x11141b2e; continue;
 }
 0x11141b2e => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x11141b40; continue; }
  pc = 0x11141b32; continue;
 }
 0x11141b32 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x11141b8b; continue;
 }
 0x11141b40 => {
  { let v: u32 = 0x3c01u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11141b49; continue;
 }
 0x11141b49 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 21u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 11u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx | cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 11u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11141b61; continue;
 }
 0x11141b61 => {
  { cpu.and32(cpu.esi, cpu.ecx); }
  if !cpu.zf { pc = 0x11141b82; continue; }
  pc = 0x11141b65; continue;
 }
 0x11141b65 => {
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
  pc = 0x11141b61; continue;
 }
 0x11141b82 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.edi); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x11141b8b; continue;
 }
 0x11141b8b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141b90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141b90); }
 let mut pc: u32 = 0x11141b90;
 loop { match pc {
 0x11141b90 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x11141c01; continue;
 }
 0x11141c01 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x11141c26; continue; }
  pc = 0x11141c0d; continue;
 }
 0x11141c0d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11141c78; continue; }
  pc = 0x11141c14; continue;
 }
 0x11141c14 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x11141c0d; continue; }
  pc = 0x11141c1f; continue;
 }
 0x11141c1f => {
  pc = 0x11141c26; continue;
 }
 0x11141c21 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x11141c26; continue;
 }
 0x11141c26 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x11141c21; continue; }
  pc = 0x11141c40; continue;
 }
 0x11141c40 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11141c78; continue; }
  pc = 0x11141c44; continue;
 }
 0x11141c44 => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x11141c6f; continue; }
  pc = 0x11141c48; continue;
 }
 0x11141c48 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x11141c62; continue; }
  pc = 0x11141c50; continue;
 }
 0x11141c50 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if cpu.zf { pc = 0x11141c5a; continue; }
  pc = 0x11141c58; continue;
 }
 0x11141c58 => {
  pc = 0x11141c21; continue;
 }
 0x11141c5a => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141c62 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141c6f => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141c78 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141ba0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141ba0); }
 let mut pc: u32 = 0x11141ba0;
 loop { match pc {
 0x11141ba0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x11141bbc; continue; }
  pc = 0x11141bad; continue;
 }
 0x11141bad => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x11141bef; continue; }
  pc = 0x11141bb4; continue;
 }
 0x11141bb4 => {
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x11141bad; continue; }
  pc = 0x11141bbc; continue;
 }
 0x11141bbc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x11141bbc; continue; }
  pc = 0x11141bd4; continue;
 }
 0x11141bd4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x11141bfe; continue; }
  pc = 0x11141bdb; continue;
 }
 0x11141bdb => {
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x11141bf9; continue; }
  pc = 0x11141bdf; continue;
 }
 0x11141bdf => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x11141bf4; continue; }
  pc = 0x11141be6; continue;
 }
 0x11141be6 => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x11141bef; continue; }
  pc = 0x11141bed; continue;
 }
 0x11141bed => {
  pc = 0x11141bbc; continue;
 }
 0x11141bef => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x11141c01; continue;
 }
 0x11141bf4 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x11141c01; continue;
 }
 0x11141bf9 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x11141c01; continue;
 }
 0x11141bfe => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ecx); cpu.edi = v; }
  pc = 0x11141c01; continue;
 }
 0x11141c01 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if cpu.zf { pc = 0x11141c26; continue; }
  pc = 0x11141c0d; continue;
 }
 0x11141c0d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11141c78; continue; }
  pc = 0x11141c14; continue;
 }
 0x11141c14 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x11141c0d; continue; }
  pc = 0x11141c1f; continue;
 }
 0x11141c1f => {
  pc = 0x11141c26; continue;
 }
 0x11141c21 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  pc = 0x11141c26; continue;
 }
 0x11141c26 => {
  { let v: u32 = 0x7efefeffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0x81010100u32); }
  if cpu.zf { pc = 0x11141c21; continue; }
  pc = 0x11141c40; continue;
 }
 0x11141c40 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11141c78; continue; }
  pc = 0x11141c44; continue;
 }
 0x11141c44 => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x11141c6f; continue; }
  pc = 0x11141c48; continue;
 }
 0x11141c48 => {
  { cpu.and32(cpu.edx, 0xff0000u32); }
  if cpu.zf { pc = 0x11141c62; continue; }
  pc = 0x11141c50; continue;
 }
 0x11141c50 => {
  { cpu.and32(cpu.edx, 0xff000000u32); }
  if cpu.zf { pc = 0x11141c5a; continue; }
  pc = 0x11141c58; continue;
 }
 0x11141c58 => {
  pc = 0x11141c21; continue;
 }
 0x11141c5a => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141c62 => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141c6f => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141c78 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141c80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141c80); }
 let mut pc: u32 = 0x11141c80;
 loop { match pc {
 0x11141c80 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11141cd3; continue; }
  pc = 0x11141c8c; continue;
 }
 0x11141c8c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.sub32(cpu.edx, 0x4u32); }
  if cpu.cf { pc = 0x11141cc7; continue; }
  pc = 0x11141c9a; continue;
 }
 0x11141c9a => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x11141ca9; continue; }
  pc = 0x11141ca1; continue;
 }
 0x11141ca1 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  pc = 0x11141ca3; continue;
 }
 0x11141ca3 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11141ca3; continue; }
  pc = 0x11141ca9; continue;
 }
 0x11141ca9 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x11141cc7; continue; }
  pc = 0x11141cc1; continue;
 }
 0x11141cc1 => {
  { cpu.stos(4, true); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11141ccd; continue; }
  pc = 0x11141cc7; continue;
 }
 0x11141cc7 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x11141cc7; continue; }
  pc = 0x11141ccd; continue;
 }
 0x11141ccd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141cd3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141cd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141cd8); }
 let mut pc: u32 = 0x11141cd8;
 loop { match pc {
 0x11141cd8 => {
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x11141cdf); f_1113b10c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141ce1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141ce1); }
 let mut pc: u32 = 0x11141ce1;
 loop { match pc {
 0x11141ce1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x112ce8e8u32; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x11153014u32); cpu.push(0x11141cf3); cpu.call(t);
  { let v: u32 = cpu.r32(0x11153010u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x112ce8e4u32), cpu.ebx); }
  if cpu.zf { pc = 0x11141d11; continue; }
  pc = 0x11141d03; continue;
 }
 0x11141d03 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11141d06); cpu.call(t);
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x11141d0d); f_1113ea39(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x11141d11; continue;
 }
 0x11141d11 => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11141d1f); f_11141d3e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11141d33; continue; }
  pc = 0x11141d29; continue;
 }
 0x11141d29 => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x11141d30); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11141d36; continue;
 }
 0x11141d33 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11141d36); cpu.call(t);
  pc = 0x11141d36; continue;
 }
 0x11141d36 => {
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
pub fn f_11141d3e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141d3e); }
 let mut pc: u32 = 0x11141d3e;
 loop { match pc {
 0x11141d3e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x11141d61; continue; }
  pc = 0x11141d4c; continue;
 }
 0x11141d4c => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if cpu.zf { pc = 0x11141d61; continue; }
  pc = 0x11141d51; continue;
 }
 0x11141d51 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x11141d67; continue; }
  pc = 0x11141d57; continue;
 }
 0x11141d57 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11141d61; continue; }
  pc = 0x11141d5e; continue;
 }
 0x11141d5e => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11141d61; continue;
 }
 0x11141d61 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11141d63; continue;
 }
 0x11141d63 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141d67 => {
  { cpu.sub32(cpu.r32(0x112cde18u32), cpu.ebx); }
  if !cpu.zf { pc = 0x11141d82; continue; }
  pc = 0x11141d6f; continue;
 }
 0x11141d6f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11141d7d; continue; }
  pc = 0x11141d76; continue;
 }
 0x11141d76 => {
  { let v: u16 = (cpu.eax as u8) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11141d7d; continue;
 }
 0x11141d7d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x11141d63; continue;
 }
 0x11141d82 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))), 0x80u8); }
  if cpu.zf { pc = 0x11141de0; continue; }
  pc = 0x11141d92; continue;
 }
 0x11141d92 => {
  { let v: u32 = cpu.r32(0x1118bc1cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11141dc6; continue; }
  pc = 0x11141d9c; continue;
 }
 0x11141d9c => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11141dd0; continue; }
  pc = 0x11141da1; continue;
 }
 0x11141da1 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x112cde28u32); cpu.push(v); }
  let t = cpu.r32(0x11153088u32); cpu.push(0x11141dbd); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x1118bc1cu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x11141d63; continue; }
  pc = 0x11141dc6; continue;
 }
 0x11141dc6 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.eax); }
  if cpu.cf { pc = 0x11141dd0; continue; }
  pc = 0x11141dcb; continue;
 }
 0x11141dcb => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x11141d63; continue; }
  pc = 0x11141dd0; continue;
 }
 0x11141dd0 => {
  cpu.push(0x11141dd5); f_11142606(cpu);
  { let v: u32 = 0x2au32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11141d63; continue;
 }
 0x11141de0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x9u32; cpu.push(v); }
  { let v = cpu.r32(0x112cde28u32); cpu.push(v); }
  let t = cpu.r32(0x11153088u32); cpu.push(0x11141dfd); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11141d7d; continue; }
  pc = 0x11141e05; continue;
 }
 0x11141e05 => {
  pc = 0x11141dd0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141e10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141e10); }
 let mut pc: u32 = 0x11141e10;
 loop { match pc {
 0x11141e10 => {
  { cpu.sub8((cpu.ecx as u8), 0x40u8); }
  if !cpu.cf { pc = 0x11141e2a; continue; }
  pc = 0x11141e15; continue;
 }
 0x11141e15 => {
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if !cpu.cf { pc = 0x11141e20; continue; }
  pc = 0x11141e1a; continue;
 }
 0x11141e1a => {
  { let v: u32 = cpu.shld32(cpu.edx, cpu.eax, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141e20 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) & 0x1fu8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141e2a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141e2f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141e2f); }
 let mut pc: u32 = 0x11141e2f;
 loop { match pc {
 0x11141e2f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x83u8); }
  if cpu.zf { pc = 0x11141f06; continue; }
  pc = 0x11141e3f; continue;
 }
 0x11141e3f => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11141f06; continue; }
  pc = 0x11141e47; continue;
 }
 0x11141e47 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x11141e55; continue; }
  pc = 0x11141e4b; continue;
 }
 0x11141e4b => {
  { let v: u8 = (cpu.eax as u8) | 0x20u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x11141f06; continue;
 }
 0x11141e55 => {
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and16((cpu.eax as u16), 0x10cu16); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x11141e69; continue; }
  pc = 0x11141e60; continue;
 }
 0x11141e60 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11141e66); f_111412a1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11141e6e; continue;
 }
 0x11141e69 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11141e6e; continue;
 }
 0x11141e6e => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x11141e7c); f_111446bd(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11141ef5; continue; }
  pc = 0x11141e86; continue;
 }
 0x11141e86 => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x11141ef5; continue; }
  pc = 0x11141e8b; continue;
 }
 0x11141e8b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.and8((cpu.edx as u8), 0x82u8); }
  if !cpu.zf { pc = 0x11141eca; continue; }
  pc = 0x11141e93; continue;
 }
 0x11141e93 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x11141eb3; continue; }
  pc = 0x11141e9c; continue;
 }
 0x11141e9c => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 5u32); cpu.edi = v; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x11141eb8; continue;
 }
 0x11141eb3 => {
  { let v: u32 = 0x1118c230u32; cpu.edi = v; }
  pc = 0x11141eb8; continue;
 }
 0x11141eb8 => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8) & 0x82u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x82u8); }
  if !cpu.zf { pc = 0x11141eca; continue; }
  pc = 0x11141ec4; continue;
 }
 0x11141ec4 => {
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x20u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  pc = 0x11141eca; continue;
 }
 0x11141eca => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esi)), 0x200u32); }
  if !cpu.zf { pc = 0x11141ee7; continue; }
  pc = 0x11141ed3; continue;
 }
 0x11141ed3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x8u8); }
  if cpu.zf { pc = 0x11141ee7; continue; }
  pc = 0x11141edb; continue;
 }
 0x11141edb => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x4u8); }
  if !cpu.zf { pc = 0x11141ee7; continue; }
  pc = 0x11141ee0; continue;
 }
 0x11141ee0 => {
  { let v: u32 = 0x1000u32; cpu.w32(0x18u32.wrapping_add(cpu.esi), v); }
  pc = 0x11141ee7; continue;
 }
 0x11141ee7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141ef5 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x10u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)) | cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x11141f06; continue;
 }
 0x11141f06 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141f0b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141f0b); }
 let mut pc: u32 = 0x11141f0b;
 loop { match pc {
 0x11141f0b => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  { let v = cpu.esi; cpu.push(v); }
  if cpu.zf { pc = 0x11141f57; continue; }
  pc = 0x11141f16; continue;
 }
 0x11141f16 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if !cpu.zf { pc = 0x11141f29; continue; }
  pc = 0x11141f21; continue;
 }
 0x11141f21 => {
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x11141f57; continue; }
  pc = 0x11141f25; continue;
 }
 0x11141f25 => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if !cpu.zf { pc = 0x11141f57; continue; }
  pc = 0x11141f29; continue;
 }
 0x11141f29 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x11141f36; continue; }
  pc = 0x11141f2f; continue;
 }
 0x11141f2f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11141f35); f_111412a1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11141f36; continue;
 }
 0x11141f36 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x11141f46; continue; }
  pc = 0x11141f3d; continue;
 }
 0x11141f3d => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x11141f57; continue; }
  pc = 0x11141f43; continue;
 }
 0x11141f43 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11141f46; continue;
 }
 0x11141f46 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x40u8); }
  if cpu.zf { pc = 0x11141f5d; continue; }
  pc = 0x11141f4c; continue;
 }
 0x11141f4c => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x11141f63; continue; }
  pc = 0x11141f54; continue;
 }
 0x11141f54 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11141f57; continue;
 }
 0x11141f57 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11141f5a; continue;
 }
 0x11141f5a => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11141f5d => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11141f63; continue;
 }
 0x11141f63 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.eax as u8) & 0xefu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) | 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x11141f5a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11141f79(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11141f79); }
 let mut pc: u32 = 0x11141f79;
 loop { match pc {
 0x11141f79 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = 0x11158b28u32; cpu.push(v); }
  { let v = 0x1113d794u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x112cdf40u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x11141fe8; continue; }
  pc = 0x11141faa; continue;
 }
 0x11141faa => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x111587ccu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x111530ccu32); cpu.push(0x11141fbe); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11141fc6; continue; }
  pc = 0x11141fc2; continue;
 }
 0x11141fc2 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11141fe3; continue;
 }
 0x11141fc6 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x111587c8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111530c8u32); cpu.push(0x11141fd8); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111420ae; continue; }
  pc = 0x11141fe0; continue;
 }
 0x11141fe0 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x11141fe3; continue;
 }
 0x11141fe3 => {
  { let v: u32 = cpu.eax; cpu.w32(0x112cdf40u32, v); }
  pc = 0x11141fe8; continue;
 }
 0x11141fe8 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x11142011; continue; }
  pc = 0x11141fed; continue;
 }
 0x11141fed => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x11141ff9; continue; }
  pc = 0x11141ff4; continue;
 }
 0x11141ff4 => {
  { let v: u32 = cpu.r32(0x112cde18u32); cpu.eax = v; }
  pc = 0x11141ff9; continue;
 }
 0x11141ff9 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111530c8u32); cpu.push(0x1114200c); cpu.call(t);
  pc = 0x111420b0; continue;
 }
 0x11142011 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x111420ae; continue; }
  pc = 0x1114201a; continue;
 }
 0x1114201a => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), cpu.ebx); }
  if !cpu.zf { pc = 0x11142027; continue; }
  pc = 0x1114201f; continue;
 }
 0x1114201f => {
  { let v: u32 = cpu.r32(0x112cde28u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142027; continue;
 }
 0x11142027 => {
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
  let t = cpu.r32(0x11153088u32); cpu.push(0x11142044); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x111420ae; continue; }
  pc = 0x1114204b; continue;
 }
 0x1114204b => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x3u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x1114205d); f_1113a080(cpu);
  { let v: u32 = cpu.esp; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1114206d); f_11141c80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1114207d; continue;
 }
 0x1114207d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x111420ae; continue; }
  pc = 0x11142085; continue;
 }
 0x11142085 => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153088u32); cpu.push(0x1114209a); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x111420ae; continue; }
  pc = 0x1114209e; continue;
 }
 0x1114209e => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111530ccu32); cpu.push(0x111420ac); cpu.call(t);
  pc = 0x111420b0; continue;
 }
 0x111420ae => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x111420b0; continue;
 }
 0x111420b0 => {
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
pub fn f_11142072(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142072); }
 let mut pc: u32 = 0x11142072;
 loop { match pc {
 0x11142072 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142076(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142076); }
 let mut pc: u32 = 0x11142076;
 loop { match pc {
 0x11142076 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x111420ae; continue; }
  pc = 0x11142085; continue;
 }
 0x11142085 => {
  { let v = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x11153088u32); cpu.push(0x1114209a); cpu.call(t);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x111420ae; continue; }
  pc = 0x1114209e; continue;
 }
 0x1114209e => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111530ccu32); cpu.push(0x111420ac); cpu.call(t);
  pc = 0x111420b0; continue;
 }
 0x111420ae => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x111420b0; continue;
 }
 0x111420b0 => {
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
pub fn f_111420c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111420c2); }
 let mut pc: u32 = 0x111420c2;
 loop { match pc {
 0x111420c2 => {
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
  pc = 0x111420fd; continue;
 }
 0x111420fd => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x20u8); }
  if cpu.zf { pc = 0x11142113; continue; }
  pc = 0x11142104; continue;
 }
 0x11142104 => {
  { cpu.sub8((cpu.ecx as u8), 0x9u8); }
  if cpu.zf { pc = 0x11142113; continue; }
  pc = 0x11142109; continue;
 }
 0x11142109 => {
  { cpu.sub8((cpu.ecx as u8), 0xau8); }
  if cpu.zf { pc = 0x11142113; continue; }
  pc = 0x1114210e; continue;
 }
 0x1114210e => {
  { cpu.sub8((cpu.ecx as u8), 0xdu8); }
  if !cpu.zf { pc = 0x11142116; continue; }
  pc = 0x11142113; continue;
 }
 0x11142113 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x111420fd; continue;
 }
 0x11142116 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11142119; continue;
 }
 0x11142119 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0xbu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1114239c; continue; }
  pc = 0x11142125; continue;
 }
 0x11142125 => {
  pc = cpu.r32(0x11142563u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1114212c => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x1114213d; continue; }
  pc = 0x11142131; continue;
 }
 0x11142131 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1114213d; continue; }
  pc = 0x11142136; continue;
 }
 0x11142136 => {
  { let v = 0x3u32; cpu.push(v); }
  pc = 0x1114235a; continue;
 }
 0x1114213d => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x1118bc20u32)); }
  if !cpu.zf { pc = 0x1114214c; continue; }
  pc = 0x11142145; continue;
 }
 0x11142145 => {
  { let v = 0x5u32; cpu.push(v); }
  pc = 0x11142392; continue;
 }
 0x1114214c => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x11142172; continue; }
  pc = 0x11142154; continue;
 }
 0x11142154 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11142166; continue; }
  pc = 0x11142158; continue;
 }
 0x11142158 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x11142435; continue; }
  pc = 0x11142161; continue;
 }
 0x11142161 => {
  pc = 0x111421f5; continue;
 }
 0x11142166 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x8000u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x11142119; continue;
 }
 0x11142172 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x11142119; continue;
 }
 0x1114217b => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x11142188; continue; }
  pc = 0x11142183; continue;
 }
 0x11142183 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11142136; continue; }
  pc = 0x11142188; continue;
 }
 0x11142188 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x1118bc20u32)); }
  if cpu.zf { pc = 0x11142250; continue; }
  pc = 0x11142194; continue;
 }
 0x11142194 => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if cpu.zf { pc = 0x111421ca; continue; }
  pc = 0x11142199; continue;
 }
 0x11142199 => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if cpu.zf { pc = 0x111421ca; continue; }
  pc = 0x1114219e; continue;
 }
 0x1114219e => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if cpu.zf { pc = 0x111421f5; continue; }
  pc = 0x111421a3; continue;
 }
 0x111421a3 => {
  { cpu.sub8((cpu.ebx as u8), 0x43u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11142435; continue; }
  pc = 0x111421ac; continue;
 }
 0x111421ac => {
  { cpu.sub8((cpu.ebx as u8), 0x45u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111421c3; continue; }
  pc = 0x111421b1; continue;
 }
 0x111421b1 => {
  { cpu.sub8((cpu.ebx as u8), 0x63u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11142435; continue; }
  pc = 0x111421ba; continue;
 }
 0x111421ba => {
  { cpu.sub8((cpu.ebx as u8), 0x65u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11142435; continue; }
  pc = 0x111421c3; continue;
 }
 0x111421c3 => {
  { let v = 0x6u32; cpu.push(v); }
  pc = 0x11142392; continue;
 }
 0x111421ca => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = 0xbu32; cpu.push(v); }
  pc = 0x11142392; continue;
 }
 0x111421d2 => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x111421e0; continue; }
  pc = 0x111421d7; continue;
 }
 0x111421d7 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11142136; continue; }
  pc = 0x111421e0; continue;
 }
 0x111421e0 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x1118bc20u32)); }
  if cpu.zf { pc = 0x11142145; continue; }
  pc = 0x111421ec; continue;
 }
 0x111421ec => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x111423aa; continue; }
  pc = 0x111421f5; continue;
 }
 0x111421f5 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x11142119; continue;
 }
 0x111421fc => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111421ff; continue;
 }
 0x111421ff => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11142218; continue; }
  pc = 0x11142207; continue;
 }
 0x11142207 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11142211); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x11142226; continue;
 }
 0x11142218 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x11142226; continue;
 }
 0x11142226 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11142248; continue; }
  pc = 0x1114222a; continue;
 }
 0x1114222a => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x19u32); }
  if !cpu.cf { pc = 0x11142240; continue; }
  pc = 0x11142230; continue;
 }
 0x11142230 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11142243; continue;
 }
 0x11142240 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142243; continue;
 }
 0x11142243 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x111421ff; continue;
 }
 0x11142248 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x1118bc20u32)); }
  if !cpu.zf { pc = 0x111422b7; continue; }
  pc = 0x11142250; continue;
 }
 0x11142250 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11142119; continue;
 }
 0x11142257 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x11142270; continue; }
  pc = 0x11142263; continue;
 }
 0x11142263 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x11142270; continue; }
  pc = 0x11142268; continue;
 }
 0x11142268 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x11142263; continue;
 }
 0x11142270 => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11142289; continue; }
  pc = 0x11142278; continue;
 }
 0x11142278 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11142282); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x11142297; continue;
 }
 0x11142289 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x11142297; continue;
 }
 0x11142297 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111422b7; continue; }
  pc = 0x1114229b; continue;
 }
 0x1114229b => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x19u32); }
  if !cpu.cf { pc = 0x111422b2; continue; }
  pc = 0x111422a1; continue;
 }
 0x111422a1 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_sub(0x30u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x111422b2; continue;
 }
 0x111422b2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x11142270; continue;
 }
 0x111422b7 => {
  { cpu.sub8((cpu.ebx as u8), 0x2bu8); }
  if cpu.zf { pc = 0x111421ca; continue; }
  pc = 0x111422c0; continue;
 }
 0x111422c0 => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if cpu.zf { pc = 0x111421ca; continue; }
  pc = 0x111422c9; continue;
 }
 0x111422c9 => {
  pc = 0x111421a3; continue;
 }
 0x111422ce => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111422ea; continue; }
  pc = 0x111422d9; continue;
 }
 0x111422d9 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111422e3); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x111422f8; continue;
 }
 0x111422ea => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  pc = 0x111422f8; continue;
 }
 0x111422f8 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111423aa; continue; }
  pc = 0x11142300; continue;
 }
 0x11142300 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1114235b; continue;
 }
 0x11142304 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x11142314; continue; }
  pc = 0x1114230f; continue;
 }
 0x1114230f => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11142358; continue; }
  pc = 0x11142314; continue;
 }
 0x11142314 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  if cpu.zf { pc = 0x11142390; continue; }
  pc = 0x1114231c; continue;
 }
 0x1114231c => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11142384; continue; }
  pc = 0x11142320; continue;
 }
 0x11142320 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x11142438; continue; }
  pc = 0x11142329; continue;
 }
 0x11142329 => {
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x11142392; continue;
 }
 0x1114232d => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142330; continue;
 }
 0x11142330 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x1114233a; continue; }
  pc = 0x11142335; continue;
 }
 0x11142335 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x11142330; continue;
 }
 0x1114233a => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x11142435; continue; }
  pc = 0x11142343; continue;
 }
 0x11142343 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11142435; continue; }
  pc = 0x1114234c; continue;
 }
 0x1114234c => {
  pc = 0x11142358; continue;
 }
 0x1114234e => {
  { cpu.sub8((cpu.ebx as u8), 0x31u8); }
  if (cpu.sf != cpu.of) { pc = 0x11142361; continue; }
  pc = 0x11142353; continue;
 }
 0x11142353 => {
  { cpu.sub8((cpu.ebx as u8), 0x39u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11142361; continue; }
  pc = 0x11142358; continue;
 }
 0x11142358 => {
  { let v = 0x9u32; cpu.push(v); }
  pc = 0x1114235a; continue;
 }
 0x1114235a => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1114235b; continue;
 }
 0x1114235b => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x11142119; continue;
 }
 0x11142361 => {
  { cpu.sub8((cpu.ebx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x111423aa; continue; }
  pc = 0x11142366; continue;
 }
 0x11142366 => {
  pc = 0x11142329; continue;
 }
 0x11142368 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11142398; continue; }
  pc = 0x1114236e; continue;
 }
 0x1114236e => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2bu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x11142390; continue; }
  pc = 0x1114237c; continue;
 }
 0x1114237c => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11142438; continue; }
  pc = 0x11142384; continue;
 }
 0x11142384 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)) | 0xffffffffu32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x7u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x11142119; continue;
 }
 0x11142390 => {
  { let v = 0x7u32; cpu.push(v); }
  pc = 0x11142392; continue;
 }
 0x11142392 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x11142119; continue;
 }
 0x11142398 => {
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x1114239c; continue;
 }
 0x1114239c => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if cpu.zf { pc = 0x1114243a; continue; }
  pc = 0x111423a5; continue;
 }
 0x111423a5 => {
  pc = 0x11142119; continue;
 }
 0x111423aa => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1114243a; continue;
 }
 0x111423b2 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x111423bb; continue;
 }
 0x111423bb => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111423d3; continue; }
  pc = 0x111423c4; continue;
 }
 0x111423c4 => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111423cf); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x111423e2; continue;
 }
 0x111423d3 => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x111423e2; continue;
 }
 0x111423e2 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11142402; continue; }
  pc = 0x111423e6; continue;
 }
 0x111423e6 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1450u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x111423fd; continue; }
  pc = 0x111423f8; continue;
 }
 0x111423f8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x111423bb; continue;
 }
 0x111423fd => {
  { let v: u32 = 0x1451u32; cpu.esi = v; }
  pc = 0x11142402; continue;
 }
 0x11142402 => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142405; continue;
 }
 0x11142405 => {
  { cpu.sub32(cpu.r32(0x1118bc1cu32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1114241d; continue; }
  pc = 0x1114240e; continue;
 }
 0x1114240e => {
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11142419); f_1113d86c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114242c; continue;
 }
 0x1114241d => {
  { let v: u32 = cpu.r32(0x1118ba10u32); cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x4u32; cpu.eax = v; }
  pc = 0x1114242c; continue;
 }
 0x1114242c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11142435; continue; }
  pc = 0x11142430; continue;
 }
 0x11142430 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x11142405; continue;
 }
 0x11142435 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x1114243a; continue;
 }
 0x11142438 => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  pc = 0x1114243a; continue;
 }
 0x1114243a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x11142522; continue; }
  pc = 0x11142449; continue;
 }
 0x11142449 => {
  { let v = 0x18u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x11142466; continue; }
  pc = 0x11142451; continue;
 }
 0x11142451 => {
  { cpu.sub8(cpu.r8(0xffffffbbu32.wrapping_add(cpu.ebp)), 0x5u8); }
  if (cpu.sf != cpu.of) { pc = 0x1114245a; continue; }
  pc = 0x11142457; continue;
 }
 0x11142457 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffbbu32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffbbu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1114245a; continue;
 }
 0x1114245a => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142469; continue;
 }
 0x11142466 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11142469; continue;
 }
 0x11142469 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.cf || cpu.zf) { pc = 0x11142518; continue; }
  pc = 0x11142473; continue;
 }
 0x11142473 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x11142481; continue; }
  pc = 0x11142479; continue;
 }
 0x11142479 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142473; continue;
 }
 0x11142481 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11142491); f_11144363(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x111424a0; continue; }
  pc = 0x1114249e; continue;
 }
 0x1114249e => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x111424a0; continue;
 }
 0x111424a0 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x111424ab; continue; }
  pc = 0x111424a8; continue;
 }
 0x111424a8 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x111424ab; continue;
 }
 0x111424ab => {
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x111424b3; continue; }
  pc = 0x111424b0; continue;
 }
 0x111424b0 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x111424b3; continue;
 }
 0x111424b3 => {
  { cpu.sub32(cpu.eax, 0x1450u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111424ea; continue; }
  pc = 0x111424ba; continue;
 }
 0x111424ba => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111424c1; continue;
 }
 0x111424c1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x111424cd; continue;
 }
 0x111424cd => {
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11142533; continue; }
  pc = 0x111424d3; continue;
 }
 0x111424d3 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  { let v: u32 = 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142548; continue;
 }
 0x111424ea => {
  { cpu.sub32(cpu.eax, 0xffffebb0u32); }
  if (cpu.sf == cpu.of) { pc = 0x111424fa; continue; }
  pc = 0x111424f1; continue;
 }
 0x111424f1 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111424c1; continue;
 }
 0x111424fa => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11142507); f_11144b1b(cpu);
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffc2u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffc6u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffcau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x111424cd; continue;
 }
 0x11142518 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x111424cd; continue;
 }
 0x11142522 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142548; continue;
 }
 0x11142533 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11142548; continue; }
  pc = 0x11142539; continue;
 }
 0x11142539 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142548; continue;
 }
 0x11142548 => {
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
pub fn f_11142563(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142563); }
 let mut pc: u32 = 0x11142563;
 loop { match pc {
 0x11142563 => {
  { let v: u8 = cpu.sub8((cpu.eax as u8), 0x21u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if !cpu.pf() { pc = 0x1114258a; continue; }
  pc = 0x11142569; continue;
 }
 0x11142569 => {
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shl8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.ecx & 0xff)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))) & cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.and8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.unimplemented(0x11142577, "Into");
  { let v: u8 = (cpu.edx as u8) & cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x23u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edx & cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0xb2111423u32); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)))); cpu.edx = v; }
  { let v = cpu.flags(); cpu.push(v); }
  { let v: u32 = cpu.edx & cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edx = v; }
  { let v = 0x56111423u32; cpu.push(v); }
  cpu.push(0x11142599); f_1114260f(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1118c3b0u32; cpu.eax = v; }
  pc = 0x111425a6; continue;
 }
 0x1114258a => {
  { let v: u32 = cpu.adc32(cpu.r32(0x23681114u32.wrapping_add(cpu.ebx)), cpu.ebx); cpu.w32(0x23681114u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x11u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  f_11142593(cpu); return;
 }
 0x111425a6 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x111425cc; continue; }
  pc = 0x111425aa; continue;
 }
 0x111425aa => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x1118c518u32); }
  if (cpu.sf != cpu.of) { pc = 0x111425a6; continue; }
  pc = 0x111425b5; continue;
 }
 0x111425b5 => {
  { cpu.sub32(cpu.ecx, 0x13u32); }
  if cpu.cf { pc = 0x111425dc; continue; }
  pc = 0x111425ba; continue;
 }
 0x111425ba => {
  { cpu.sub32(cpu.ecx, 0x24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x111425dc; continue; }
  pc = 0x111425bf; continue;
 }
 0x111425bf => {
  cpu.push(0x111425c4); f_11142606(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111425cc => {
  cpu.push(0x111425d1); f_11142606(cpu);
  { let v: u32 = cpu.r32(0x1118c3b4u32.wrapping_add(cpu.esi.wrapping_mul(8))); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111425dc => {
  { cpu.sub32(cpu.ecx, 0xbcu32); }
  if cpu.cf { pc = 0x111425f9; continue; }
  pc = 0x111425e4; continue;
 }
 0x111425e4 => {
  { cpu.sub32(cpu.ecx, 0xcau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x111425f9; continue; }
  pc = 0x111425ec; continue;
 }
 0x111425ec => {
  cpu.push(0x111425f1); f_11142606(cpu);
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111425f9 => {
  cpu.push(0x111425fe); f_11142606(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142593(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142593); }
 let mut pc: u32 = 0x11142593;
 loop { match pc {
 0x11142593 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11142599); f_1114260f(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1118c3b0u32; cpu.eax = v; }
  pc = 0x111425a6; continue;
 }
 0x111425a6 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x111425cc; continue; }
  pc = 0x111425aa; continue;
 }
 0x111425aa => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x1118c518u32); }
  if (cpu.sf != cpu.of) { pc = 0x111425a6; continue; }
  pc = 0x111425b5; continue;
 }
 0x111425b5 => {
  { cpu.sub32(cpu.ecx, 0x13u32); }
  if cpu.cf { pc = 0x111425dc; continue; }
  pc = 0x111425ba; continue;
 }
 0x111425ba => {
  { cpu.sub32(cpu.ecx, 0x24u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x111425dc; continue; }
  pc = 0x111425bf; continue;
 }
 0x111425bf => {
  cpu.push(0x111425c4); f_11142606(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111425cc => {
  cpu.push(0x111425d1); f_11142606(cpu);
  { let v: u32 = cpu.r32(0x1118c3b4u32.wrapping_add(cpu.esi.wrapping_mul(8))); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111425dc => {
  { cpu.sub32(cpu.ecx, 0xbcu32); }
  if cpu.cf { pc = 0x111425f9; continue; }
  pc = 0x111425e4; continue;
 }
 0x111425e4 => {
  { cpu.sub32(cpu.ecx, 0xcau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x111425f9; continue; }
  pc = 0x111425ec; continue;
 }
 0x111425ec => {
  cpu.push(0x111425f1); f_11142606(cpu);
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111425f9 => {
  cpu.push(0x111425fe); f_11142606(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142606(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142606); }
 let mut pc: u32 = 0x11142606;
 loop { match pc {
 0x11142606 => {
  cpu.push(0x1114260b); f_1113bcd1(cpu);
  { let v: u32 = cpu.add32(cpu.eax, 0x8u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114260f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114260f); }
 let mut pc: u32 = 0x1114260f;
 loop { match pc {
 0x1114260f => {
  cpu.push(0x11142614); f_1113bcd1(cpu);
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142618(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142618); }
 let mut pc: u32 = 0x11142618;
 loop { match pc {
 0x11142618 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114269c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114269c); }
 let mut pc: u32 = 0x1114269c;
 loop { match pc {
 0x1114269c => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x12u32; cpu.push(v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  cpu.push(0x111426ac); f_1113ea39(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x112ce7e0u32; cpu.ebp = v; }
  pc = 0x111426bc; continue;
 }
 0x111426bc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11142760; continue; }
  pc = 0x111426c7; continue;
 }
 0x111426c7 => {
  { let v: u32 = 0x480u32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x111426cd; continue;
 }
 0x111426cd => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.cf { pc = 0x11142745; continue; }
  pc = 0x111426d1; continue;
 }
 0x111426d1 => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esi)), 0x1u8); }
  if !cpu.zf { pc = 0x1114271b; continue; }
  pc = 0x111426d7; continue;
 }
 0x111426d7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x11142700; continue; }
  pc = 0x111426dd; continue;
 }
 0x111426dd => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x111426e4); f_1113ea39(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x111426f8; continue; }
  pc = 0x111426eb; continue;
 }
 0x111426eb => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153064u32); cpu.push(0x111426f5); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x111426f8; continue;
 }
 0x111426f8 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x111426ff); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11142700; continue;
 }
 0x11142700 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x11153058u32); cpu.push(0x1114270a); cpu.call(t);
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x11142728; continue; }
  pc = 0x11142710; continue;
 }
 0x11142710 => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1115305cu32); cpu.push(0x11142717); cpu.call(t);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1114271b; continue;
 }
 0x1114271b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x480u32); cpu.eax = v; }
  pc = 0x111426cd; continue;
 }
 0x11142728 => {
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
  if !cpu.zf { pc = 0x111427ae; continue; }
  pc = 0x11142741; continue;
 }
 0x11142741 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x11142745; continue;
 }
 0x11142745 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)).wrapping_add(0x20u32); cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp.wrapping_add(0x4u32); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, 0x112ce8e0u32); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  if (cpu.sf != cpu.of) { pc = 0x111426bc; continue; }
  pc = 0x1114275e; continue;
 }
 0x1114275e => {
  pc = 0x111427ae; continue;
 }
 0x11142760 => {
  { let v: u32 = 0x480u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1114276b); f_1113a34d(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x111427ae; continue; }
  pc = 0x11142770; continue;
 }
 0x11142770 => {
  { let v: u32 = cpu.r32(0x112ce8e0u32).wrapping_add(0x20u32); cpu.w32(0x112ce8e0u32, v); }
  { let v: u32 = 0x112ce7e0u32.wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x480u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11142786; continue;
 }
 0x11142786 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x111427a2; continue; }
  pc = 0x1114278a; continue;
 }
 0x1114278a => {
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x24u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  pc = 0x11142786; continue;
 }
 0x111427a2 => {
  { let v: u32 = cpu.shl32(cpu.ebx, 5u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x111427ad); f_111428fc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x111427ae; continue;
 }
 0x111427ae => {
  { let v = 0x12u32; cpu.push(v); }
  cpu.push(0x111427b5); f_1113ea9a(cpu);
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
pub fn f_111427bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111427bf); }
 let mut pc: u32 = 0x111427bf;
 loop { match pc {
 0x111427bf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x112ce8e0u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x11142822; continue; }
  pc = 0x111427cd; continue;
 }
 0x111427cd => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x112ce7e0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0xffffffffu32); }
  if !cpu.zf { pc = 0x11142822; continue; }
  pc = 0x111427ec; continue;
 }
 0x111427ec => {
  { cpu.sub32(cpu.r32(0x112cdd40u32), 0x1u32); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x11142818; continue; }
  pc = 0x111427fa; continue;
 }
 0x111427fa => {
  { let v: u32 = cpu.sub32(cpu.ecx, 0x0u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1114280f; continue; }
  pc = 0x111427ff; continue;
 }
 0x111427ff => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x1114280a; continue; }
  pc = 0x11142802; continue;
 }
 0x11142802 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11142818; continue; }
  pc = 0x11142805; continue;
 }
 0x11142805 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  pc = 0x11142812; continue;
 }
 0x1114280a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  pc = 0x11142812; continue;
 }
 0x1114280f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xfffffff6u32; cpu.push(v); }
  pc = 0x11142812; continue;
 }
 0x11142812 => {
  let t = cpu.r32(0x111530d0u32); cpu.push(0x11142818); cpu.call(t);
  pc = 0x11142818; continue;
 }
 0x11142818 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x11142838; continue;
 }
 0x11142822 => {
  cpu.push(0x11142827); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11142832); f_1114260f(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11142838; continue;
 }
 0x11142838 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114283b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114283b); }
 let mut pc: u32 = 0x1114283b;
 loop { match pc {
 0x1114283b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x112ce8e0u32)); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x111428a1; continue; }
  pc = 0x11142849; continue;
 }
 0x11142849 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x112ce7e0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x111428a1; continue; }
  pc = 0x1114286a; continue;
 }
 0x1114286a => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if cpu.zf { pc = 0x111428a1; continue; }
  pc = 0x1114286f; continue;
 }
 0x1114286f => {
  { cpu.sub32(cpu.r32(0x112cdd40u32), 0x1u32); }
  if !cpu.zf { pc = 0x11142897; continue; }
  pc = 0x11142878; continue;
 }
 0x11142878 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  if cpu.zf { pc = 0x1114288e; continue; }
  pc = 0x1114287e; continue;
 }
 0x1114287e => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x11142889; continue; }
  pc = 0x11142881; continue;
 }
 0x11142881 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11142897; continue; }
  pc = 0x11142884; continue;
 }
 0x11142884 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff4u32; cpu.push(v); }
  pc = 0x11142891; continue;
 }
 0x11142889 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  pc = 0x11142891; continue;
 }
 0x1114288e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xfffffff6u32; cpu.push(v); }
  pc = 0x11142891; continue;
 }
 0x11142891 => {
  let t = cpu.r32(0x111530d0u32); cpu.push(0x11142897); cpu.call(t);
  pc = 0x11142897; continue;
 }
 0x11142897 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))) | 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x111428b7; continue;
 }
 0x111428a1 => {
  cpu.push(0x111428a6); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x111428b1); f_1114260f(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x111428b7; continue;
 }
 0x111428b7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111428ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111428ba); }
 let mut pc: u32 = 0x111428ba;
 loop { match pc {
 0x111428ba => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x112ce8e0u32)); }
  if !cpu.cf { pc = 0x111428e5; continue; }
  pc = 0x111428c6; continue;
 }
 0x111428c6 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  if cpu.zf { pc = 0x111428e5; continue; }
  pc = 0x111428e2; continue;
 }
 0x111428e2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111428e5 => {
  cpu.push(0x111428ea); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x111428f5); f_1114260f(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111428fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111428fc); }
 let mut pc: u32 = 0x111428fc;
 loop { match pc {
 0x111428fc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = 0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x1114294a; continue; }
  pc = 0x11142927; continue;
 }
 0x11142927 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x1114292e); f_1113ea39(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11142942; continue; }
  pc = 0x11142935; continue;
 }
 0x11142935 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153064u32); cpu.push(0x1114293f); cpu.call(t);
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x11142942; continue;
 }
 0x11142942 => {
  { let v = 0x11u32; cpu.push(v); }
  cpu.push(0x11142949); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1114294a; continue;
 }
 0x1114294a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x11153058u32); cpu.push(0x11142957); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114295b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114295b); }
 let mut pc: u32 = 0x1114295b;
 loop { match pc {
 0x1114295b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1115305cu32); cpu.push(0x1114297c); cpu.call(t);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114297d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114297d); }
 let mut pc: u32 = 0x1114297d;
 loop { match pc {
 0x1114297d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x112ce8e0u32)); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.cf { pc = 0x111429fe; continue; }
  pc = 0x1114298c; continue;
 }
 0x1114298c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = 0x112ce7e0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x111429fe; continue; }
  pc = 0x111429ac; continue;
 }
 0x111429ac => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111429b2); f_111428fc(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x1u8); }
  if cpu.zf { pc = 0x111429e5; continue; }
  pc = 0x111429bc; continue;
 }
 0x111429bc => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111429c2); f_111428ba(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111530d4u32); cpu.push(0x111429ca); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x111429d8; continue; }
  pc = 0x111429ce; continue;
 }
 0x111429ce => {
  let t = cpu.r32(0x1115304cu32); cpu.push(0x111429d4); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x111429da; continue;
 }
 0x111429d8 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x111429da; continue;
 }
 0x111429da => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x111429f3; continue; }
  pc = 0x111429de; continue;
 }
 0x111429de => {
  cpu.push(0x111429e3); f_1114260f(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x111429e5; continue;
 }
 0x111429e5 => {
  cpu.push(0x111429ea); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x111429f3; continue;
 }
 0x111429f3 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111429f9); f_1114295b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11142a0c; continue;
 }
 0x111429fe => {
  cpu.push(0x11142a03); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11142a0c; continue;
 }
 0x11142a0c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142a10); }
 let mut pc: u32 = 0x11142a10;
 loop { match pc {
 0x11142a10 => {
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
  if cpu.zf { pc = 0x11142a36; continue; }
  pc = 0x11142a2d; continue;
 }
 0x11142a2d => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x10u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142a41; continue;
 }
 0x11142a36 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142a41; continue;
 }
 0x11142a41 => {
  { let v: u32 = 0x8000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x11142a5b; continue; }
  pc = 0x11142a4a; continue;
 }
 0x11142a4a => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x40u8); }
  if !cpu.zf { pc = 0x11142a57; continue; }
  pc = 0x11142a4f; continue;
 }
 0x11142a4f => {
  { cpu.sub32(cpu.r32(0x112cdfd0u32), cpu.eax); }
  if cpu.zf { pc = 0x11142a5b; continue; }
  pc = 0x11142a57; continue;
 }
 0x11142a57 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x80u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142a5b; continue;
 }
 0x11142a5b => {
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ebx); cpu.eax = v; }
  if cpu.zf { pc = 0x11142a82; continue; }
  pc = 0x11142a66; continue;
 }
 0x11142a66 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11142a79; continue; }
  pc = 0x11142a69; continue;
 }
 0x11142a69 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11142b14; continue; }
  pc = 0x11142a70; continue;
 }
 0x11142a70 => {
  { let v: u32 = 0xc0000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142a89; continue;
 }
 0x11142a79 => {
  { let v: u32 = 0x40000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142a89; continue;
 }
 0x11142a82 => {
  { let v: u32 = 0x80000000u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142a89; continue;
 }
 0x11142a89 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x11142ab7; continue; }
  pc = 0x11142a91; continue;
 }
 0x11142a91 => {
  { cpu.sub32(cpu.eax, 0x20u32); }
  if cpu.zf { pc = 0x11142aae; continue; }
  pc = 0x11142a96; continue;
 }
 0x11142a96 => {
  { cpu.sub32(cpu.eax, 0x30u32); }
  if cpu.zf { pc = 0x11142aa5; continue; }
  pc = 0x11142a9b; continue;
 }
 0x11142a9b => {
  { cpu.sub32(cpu.eax, 0x40u32); }
  if !cpu.zf { pc = 0x11142b14; continue; }
  pc = 0x11142aa0; continue;
 }
 0x11142aa0 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142aba; continue;
 }
 0x11142aa5 => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142aba; continue;
 }
 0x11142aae => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142aba; continue;
 }
 0x11142ab7 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142aba; continue;
 }
 0x11142aba => {
  { let v: u32 = 0x700u32; cpu.edx = v; }
  { let v: u32 = 0x400u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x100u32; cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11142b00; continue; }
  pc = 0x11142acf; continue;
 }
 0x11142acf => {
  if cpu.zf { pc = 0x11142afb; continue; }
  pc = 0x11142ad1; continue;
 }
 0x11142ad1 => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x11142afb; continue; }
  pc = 0x11142ad5; continue;
 }
 0x11142ad5 => {
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.zf { pc = 0x11142af2; continue; }
  pc = 0x11142ad9; continue;
 }
 0x11142ad9 => {
  { cpu.sub32(cpu.ecx, 0x200u32); }
  if cpu.zf { pc = 0x11142b2e; continue; }
  pc = 0x11142ae1; continue;
 }
 0x11142ae1 => {
  { cpu.sub32(cpu.ecx, 0x300u32); }
  if !cpu.zf { pc = 0x11142b14; continue; }
  pc = 0x11142ae9; continue;
 }
 0x11142ae9 => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142b3e; continue;
 }
 0x11142af2 => {
  { let v: u32 = 0x4u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142b3e; continue;
 }
 0x11142afb => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142b3e; continue;
 }
 0x11142b00 => {
  { cpu.sub32(cpu.ecx, 0x500u32); }
  if cpu.zf { pc = 0x11142b37; continue; }
  pc = 0x11142b08; continue;
 }
 0x11142b08 => {
  { cpu.sub32(cpu.ecx, 0x600u32); }
  if cpu.zf { pc = 0x11142b2e; continue; }
  pc = 0x11142b10; continue;
 }
 0x11142b10 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x11142b37; continue; }
  pc = 0x11142b14; continue;
 }
 0x11142b14 => {
  cpu.push(0x11142b19); f_11142606(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11142b24); f_1114260f(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11142cda; continue;
 }
 0x11142b2e => {
  { let v: u32 = 0x5u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142b3e; continue;
 }
 0x11142b37 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142b3e; continue;
 }
 0x11142b3e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x80u32; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x11142b5d; continue; }
  pc = 0x11142b4a; continue;
 }
 0x11142b4a => {
  { let v: u32 = cpu.r32(0x112cdd44u32); cpu.ecx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x11142b5d; continue; }
  pc = 0x11142b5a; continue;
 }
 0x11142b5a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11142b5d; continue;
 }
 0x11142b5d => {
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if cpu.zf { pc = 0x11142b6b; continue; }
  pc = 0x11142b61; continue;
 }
 0x11142b61 => {
  { let v: u32 = cpu.esi | 0x4000000u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142b6b; continue;
 }
 0x11142b6b => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x11142b72; continue; }
  pc = 0x11142b70; continue;
 }
 0x11142b70 => {
  { let v: u32 = cpu.esi | cpu.edi; cpu.esi = v; }
  pc = 0x11142b72; continue;
 }
 0x11142b72 => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x11142b7e; continue; }
  pc = 0x11142b76; continue;
 }
 0x11142b76 => {
  { let v: u32 = cpu.esi | 0x8000000u32; cpu.esi = v; }
  pc = 0x11142b88; continue;
 }
 0x11142b7e => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x11142b88; continue; }
  pc = 0x11142b82; continue;
 }
 0x11142b82 => {
  { let v: u32 = cpu.esi | 0x10000000u32; cpu.esi = v; }
  pc = 0x11142b88; continue;
 }
 0x11142b88 => {
  cpu.push(0x11142b8d); f_1114269c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x11142bb0; continue; }
  pc = 0x11142b96; continue;
 }
 0x11142b96 => {
  cpu.push(0x11142b9b); f_11142606(cpu);
  { let v: u32 = 0x18u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x11142ba6); f_1114260f(cpu);
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x11142cda; continue;
 }
 0x11142bb0 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0x111530d8u32); cpu.push(0x11142bc9); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x11142be3; continue; }
  pc = 0x11142bcf; continue;
 }
 0x11142bcf => {
  let t = cpu.r32(0x1115304cu32); cpu.push(0x11142bd5); cpu.call(t);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11142bdb); f_11142593(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x11142cd1; continue;
 }
 0x11142be3 => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x1115309cu32); cpu.push(0x11142bea); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11142bf7; continue; }
  pc = 0x11142bee; continue;
 }
 0x11142bee => {
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x11153060u32); cpu.push(0x11142bf5); cpu.call(t);
  pc = 0x11142bcf; continue;
 }
 0x11142bf7 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x11142c02; continue; }
  pc = 0x11142bfc; continue;
 }
 0x11142bfc => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x40u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142c0b; continue;
 }
 0x11142c02 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x11142c0b; continue; }
  pc = 0x11142c07; continue;
 }
 0x11142c07 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142c0b; continue;
 }
 0x11142c0b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11142c12); f_111427bf(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x112ce7e0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) | 0x1u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u8 = cpu.and8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x48u8); cpu.w8(0xbu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  if !cpu.zf { pc = 0x11142cb8; continue; }
  pc = 0x11142c40; continue;
 }
 0x11142c40 => {
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if cpu.zf { pc = 0x11142cb8; continue; }
  pc = 0x11142c45; continue;
 }
 0x11142c45 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x11142cb8; continue; }
  pc = 0x11142c4b; continue;
 }
 0x11142c4b => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11142c55); f_1114103e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x11142c79; continue; }
  pc = 0x11142c60; continue;
 }
 0x11142c60 => {
  cpu.push(0x11142c65); f_1114260f(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x83u32); }
  if cpu.zf { pc = 0x11142cb8; continue; }
  pc = 0x11142c6d; continue;
 }
 0x11142c6d => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11142c73); f_1113e45e(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x11142cd1; continue;
 }
 0x11142c79 => {
  { let v: u8 = cpu.r8(0x13u32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0x13u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x13u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11142c89); f_11144722(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11142ca6; continue; }
  pc = 0x11142c90; continue;
 }
 0x11142c90 => {
  { cpu.sub8(cpu.r8(0x13u32.wrapping_add(cpu.ebp)), 0x1au8); }
  if !cpu.zf { pc = 0x11142ca6; continue; }
  pc = 0x11142c96; continue;
 }
 0x11142c96 => {
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11142c9f); f_11144b97(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x11142c6d; continue; }
  pc = 0x11142ca6; continue;
 }
 0x11142ca6 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11142cb0); f_1114103e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x11142c6d; continue; }
  pc = 0x11142cb8; continue;
 }
 0x11142cb8 => {
  { cpu.sub8(cpu.r8(0xbu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x11142ccf; continue; }
  pc = 0x11142cbe; continue;
 }
 0x11142cbe => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x8u8); }
  if cpu.zf { pc = 0x11142ccf; continue; }
  pc = 0x11142cc4; continue;
 }
 0x11142cc4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = cpu.or8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x20u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x11142ccf; continue;
 }
 0x11142ccf => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x11142cd1; continue;
 }
 0x11142cd1 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11142cd7); f_1114295b(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11142cda; continue;
 }
 0x11142cda => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142d5a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142d5a); }
 let mut pc: u32 = 0x11142d5a;
 loop { match pc {
 0x11142d5a => {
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
  if cpu.zf { pc = 0x11142d9f; continue; }
  pc = 0x11142d74; continue;
 }
 0x11142d74 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11142d9b; continue; }
  pc = 0x11142d77; continue;
 }
 0x11142d77 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11142d97; continue; }
  pc = 0x11142d7a; continue;
 }
 0x11142d7a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11142d93; continue; }
  pc = 0x11142d7d; continue;
 }
 0x11142d7d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11142d9f; continue; }
  pc = 0x11142d80; continue;
 }
 0x11142d80 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11142d8b; continue; }
  pc = 0x11142d84; continue;
 }
 0x11142d84 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11142df5; continue; }
  pc = 0x11142d87; continue;
 }
 0x11142d87 => {
  { let v = 0x10u32; cpu.push(v); }
  pc = 0x11142da1; continue;
 }
 0x11142d8b => {
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11142df5; continue;
 }
 0x11142d93 => {
  { let v = 0x12u32; cpu.push(v); }
  pc = 0x11142da1; continue;
 }
 0x11142d97 => {
  { let v = 0x11u32; cpu.push(v); }
  pc = 0x11142da1; continue;
 }
 0x11142d9b => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x11142da1; continue;
 }
 0x11142d9f => {
  { let v = 0x8u32; cpu.push(v); }
  pc = 0x11142da1; continue;
 }
 0x11142da1 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x18u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11142dad); f_1113dd42(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11142df5; continue; }
  pc = 0x11142db4; continue;
 }
 0x11142db4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x11142dcc; continue; }
  pc = 0x11142dbc; continue;
 }
 0x11142dbc => {
  { cpu.sub32(cpu.eax, 0x16u32); }
  if cpu.zf { pc = 0x11142dcc; continue; }
  pc = 0x11142dc1; continue;
 }
 0x11142dc1 => {
  { cpu.sub32(cpu.eax, 0x1du32); }
  if cpu.zf { pc = 0x11142dcc; continue; }
  pc = 0x11142dc6; continue;
 }
 0x11142dc6 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)) & 0xfffffffeu32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142dde; continue;
 }
 0x11142dcc => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.ecx & 0xffffffe3u32; cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf64(0xffffffd0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ecx | 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11142dde; continue;
 }
 0x11142dde => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11142df2); f_1113da8f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x11142df5; continue;
 }
 0x11142df5 => {
  { let v = 0xffffu32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11142e02); f_1113e1ce(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x8u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x11142e1d; continue; }
  pc = 0x11142e09; continue;
 }
 0x11142e09 => {
  { cpu.sub32(cpu.r32(0x1118c518u32), 0x0u32); }
  if !cpu.zf { pc = 0x11142e1d; continue; }
  pc = 0x11142e12; continue;
 }
 0x11142e12 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11142e18); f_11142618(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11142e25; continue; }
  pc = 0x11142e1d; continue;
 }
 0x11142e1d => {
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x11142e24); f_1113dfe1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11142e25; continue;
 }
 0x11142e25 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142e30); }
 let mut pc: u32 = 0x11142e30;
 loop { match pc {
 0x11142e30 => {
  { let v = cpu.rf80(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.rf80(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  pc = 0x11142e38; continue;
 }
 0x11142e38 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.cf { pc = 0x11142eca; continue; }
  pc = 0x11142e44; continue;
 }
 0x11142e44 => {
  { let v: u32 = cpu.eax ^ 0xe000000u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, 0xe000000u32); }
  if cpu.zf { pc = 0x11142e53; continue; }
  pc = 0x11142e50; continue;
 }
 0x11142e50 => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11142e53 => {
  { let v: u32 = cpu.shr32(cpu.eax, 28u32); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x1118c520u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x11142e62; continue; }
  pc = 0x11142e5f; continue;
 }
 0x11142e5f => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11142e62 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  if cpu.zf { pc = 0x11142ed4; continue; }
  pc = 0x11142e6d; continue;
 }
 0x11142e6d => {
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if cpu.zf { pc = 0x11142ed4; continue; }
  pc = 0x11142e74; continue;
 }
 0x11142e74 => {
  { let v = cpu.fpu_control; cpu.w16(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x33fu32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xf3ffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x20u32.wrapping_add(cpu.esp)); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x11142eb3; continue; }
  pc = 0x11142e9c; continue;
 }
 0x11142e9c => {
  { let v = cpu.st(0) * cpu.rf32(0x1118c530u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.rf32(0x1118c530u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fpu_control = cpu.r16(0x1cu32.wrapping_add(cpu.esp)); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11142eb3 => {
  { let v = cpu.st(0) * cpu.rf32(0x1118c534u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.rf32(0x1118c534u32); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fpu_control = cpu.r16(0x1cu32.wrapping_add(cpu.esp)); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11142eca => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  if !cpu.zf { pc = 0x11142ed7; continue; }
  pc = 0x11142ed4; continue;
 }
 0x11142ed4 => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11142ed7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x11142ed4; continue; }
  pc = 0x11142ee2; continue;
 }
 0x11142ee2 => {
  { let v = cpu.fpu_control; cpu.w16(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x33fu32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xf3ffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x20u32.wrapping_add(cpu.esp)); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  if cpu.zf { pc = 0x11142f18; continue; }
  pc = 0x11142f07; continue;
 }
 0x11142f07 => {
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if cpu.zf { pc = 0x11142f40; continue; }
  pc = 0x11142f0e; continue;
 }
 0x11142f0e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.cf { pc = 0x11142f40; continue; }
  pc = 0x11142f16; continue;
 }
 0x11142f16 => {
  pc = 0x11142f20; continue;
 }
 0x11142f18 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.cf { pc = 0x11142f40; continue; }
  pc = 0x11142f20; continue;
 }
 0x11142f20 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf32(0x1118c538u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0x4u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf80(0x10u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  {  }
  { cpu.fpu_control = cpu.r16(0x1cu32.wrapping_add(cpu.esp)); }
  pc = 0x11142e38; continue;
 }
 0x11142f40 => {
  { cpu.fpu_control = cpu.r16(0x1cu32.wrapping_add(cpu.esp)); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142f54(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142f54); }
 let mut pc: u32 = 0x11142f54;
 loop { match pc {
 0x11142f54 => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142f5a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142f5a); }
 let mut pc: u32 = 0x11142f5a;
 loop { match pc {
 0x11142f5a => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11142f5d, "Int");
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142f65(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142f65); }
 let mut pc: u32 = 0x11142f65;
 loop { match pc {
 0x11142f65 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11142f68, "Int");
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142f70); }
 let mut pc: u32 = 0x11142f70;
 loop { match pc {
 0x11142f70 => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142f76(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142f76); }
 let mut pc: u32 = 0x11142f76;
 loop { match pc {
 0x11142f76 => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142f7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142f7c); }
 let mut pc: u32 = 0x11142f7c;
 loop { match pc {
 0x11142f7c => {
  { let v = cpu.st(0) / cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142f82(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142f82); }
 let mut pc: u32 = 0x11142f82;
 loop { match pc {
 0x11142f82 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11142f94); f_11142e30(cpu);
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142f9e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142f9e); }
 let mut pc: u32 = 0x11142f9e;
 loop { match pc {
 0x11142f9e => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11142fa1, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11142faf); f_11142e30(cpu);
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142fb9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142fb9); }
 let mut pc: u32 = 0x11142fb9;
 loop { match pc {
 0x11142fb9 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11142fbc, "Int");
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11142fd2); f_11142e30(cpu);
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142fda(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142fda); }
 let mut pc: u32 = 0x11142fda;
 loop { match pc {
 0x11142fda => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11142fe6); f_11142e30(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142fea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142fea); }
 let mut pc: u32 = 0x11142fea;
 loop { match pc {
 0x11142fea => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11142ff6); f_11142e30(cpu);
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11142ffe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11142ffe); }
 let mut pc: u32 = 0x11142ffe;
 loop { match pc {
 0x11142ffe => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1114300a); f_11142e30(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114300e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114300e); }
 let mut pc: u32 = 0x1114300e;
 loop { match pc {
 0x1114300e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143022); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114302e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114302e); }
 let mut pc: u32 = 0x1114302e;
 loop { match pc {
 0x1114302e => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11143031, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143041); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114304d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114304d); }
 let mut pc: u32 = 0x1114304d;
 loop { match pc {
 0x1114304d => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11143050, "Int");
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143068); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143072(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143072); }
 let mut pc: u32 = 0x11143072;
 loop { match pc {
 0x11143072 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143080); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143086(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143086); }
 let mut pc: u32 = 0x11143086;
 loop { match pc {
 0x11143086 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143094); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114309e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114309e); }
 let mut pc: u32 = 0x1114309e;
 loop { match pc {
 0x1114309e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111430ac); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111430b2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111430b2); }
 let mut pc: u32 = 0x111430b2;
 loop { match pc {
 0x111430b2 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111430c6); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111430d2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111430d2); }
 let mut pc: u32 = 0x111430d2;
 loop { match pc {
 0x111430d2 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x111430d5, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111430e5); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111430f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111430f1); }
 let mut pc: u32 = 0x111430f1;
 loop { match pc {
 0x111430f1 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x111430f4, "Int");
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1114310c); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143116(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143116); }
 let mut pc: u32 = 0x11143116;
 loop { match pc {
 0x11143116 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143124); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114312a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114312a); }
 let mut pc: u32 = 0x1114312a;
 loop { match pc {
 0x1114312a => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143138); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143142(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143142); }
 let mut pc: u32 = 0x11143142;
 loop { match pc {
 0x11143142 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143150); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143156(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143156); }
 let mut pc: u32 = 0x11143156;
 loop { match pc {
 0x11143156 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1114316a); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143176(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143176); }
 let mut pc: u32 = 0x11143176;
 loop { match pc {
 0x11143176 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11143179, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143189); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143195(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143195); }
 let mut pc: u32 = 0x11143195;
 loop { match pc {
 0x11143195 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11143198, "Int");
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111431b0); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111431ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111431ba); }
 let mut pc: u32 = 0x111431ba;
 loop { match pc {
 0x111431ba => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111431c8); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111431ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111431ce); }
 let mut pc: u32 = 0x111431ce;
 loop { match pc {
 0x111431ce => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111431dc); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111431e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111431e6); }
 let mut pc: u32 = 0x111431e6;
 loop { match pc {
 0x111431e6 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111431f4); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(3); cpu.set_st(0, b); cpu.set_st(3, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111431fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111431fa); }
 let mut pc: u32 = 0x111431fa;
 loop { match pc {
 0x111431fa => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1114320e); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114321a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114321a); }
 let mut pc: u32 = 0x1114321a;
 loop { match pc {
 0x1114321a => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1114321d, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1114322d); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143239(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143239); }
 let mut pc: u32 = 0x11143239;
 loop { match pc {
 0x11143239 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x1114323c, "Int");
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143254); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114325e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114325e); }
 let mut pc: u32 = 0x1114325e;
 loop { match pc {
 0x1114325e => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1114326c); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143272(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143272); }
 let mut pc: u32 = 0x11143272;
 loop { match pc {
 0x11143272 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143280); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114328a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114328a); }
 let mut pc: u32 = 0x1114328a;
 loop { match pc {
 0x1114328a => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143298); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(4); cpu.set_st(0, b); cpu.set_st(4, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114329e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114329e); }
 let mut pc: u32 = 0x1114329e;
 loop { match pc {
 0x1114329e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111432b2); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111432be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111432be); }
 let mut pc: u32 = 0x111432be;
 loop { match pc {
 0x111432be => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x111432c1, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111432d1); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111432dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111432dd); }
 let mut pc: u32 = 0x111432dd;
 loop { match pc {
 0x111432dd => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x111432e0, "Int");
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111432f8); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143302(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143302); }
 let mut pc: u32 = 0x11143302;
 loop { match pc {
 0x11143302 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143310); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143316(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143316); }
 let mut pc: u32 = 0x11143316;
 loop { match pc {
 0x11143316 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143324); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114332e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114332e); }
 let mut pc: u32 = 0x1114332e;
 loop { match pc {
 0x1114332e => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1114333c); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(5); cpu.set_st(0, b); cpu.set_st(5, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143342(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143342); }
 let mut pc: u32 = 0x11143342;
 loop { match pc {
 0x11143342 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143356); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143362(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143362); }
 let mut pc: u32 = 0x11143362;
 loop { match pc {
 0x11143362 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11143365, "Int");
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143375); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143381(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143381); }
 let mut pc: u32 = 0x11143381;
 loop { match pc {
 0x11143381 => {
  { let v: u32 = cpu.esp.wrapping_add(0x2cu32); cpu.esp = v; }
  cpu.unimplemented(0x11143384, "Int");
  { let a = cpu.st(0); let b = cpu.st(7); cpu.set_st(0, b); cpu.set_st(7, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x20u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x1114339c); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0x20u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111433a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111433a6); }
 let mut pc: u32 = 0x111433a6;
 loop { match pc {
 0x111433a6 => {
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111433b4); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111433ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111433ba); }
 let mut pc: u32 = 0x111433ba;
 loop { match pc {
 0x111433ba => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111433c8); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111433d2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111433d2); }
 let mut pc: u32 = 0x111433d2;
 loop { match pc {
 0x111433d2 => {
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x111433e0); f_11142e30(cpu);
  { let a = cpu.st(0); let b = cpu.st(6); cpu.set_st(0, b); cpu.set_st(6, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143621(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143621); }
 let mut pc: u32 = 0x11143621;
 loop { match pc {
 0x11143621 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11143631); f_11142e30(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143c4d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143c4d); }
 let mut pc: u32 = 0x11143c4d;
 loop { match pc {
 0x11143c4d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x11143c5d); f_1113ea39(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11143c65); f_11143dfa(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x112ce598u32)); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x11143c7b; continue; }
  pc = 0x11143c74; continue;
 }
 0x11143c74 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x11143deb; continue;
 }
 0x11143c7b => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11143dd9; continue; }
  pc = 0x11143c83; continue;
 }
 0x11143c83 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x1118c688u32; cpu.eax = v; }
  pc = 0x11143c8a; continue;
 }
 0x11143c8a => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.ebx); }
  if cpu.zf { pc = 0x11143d02; continue; }
  pc = 0x11143c8e; continue;
 }
 0x11143c8e => {
  { let v: u32 = cpu.eax.wrapping_add(0x30u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x1118c778u32); }
  if (cpu.sf != cpu.of) { pc = 0x11143c8a; continue; }
  pc = 0x11143c99; continue;
 }
 0x11143c99 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x111530dcu32); cpu.push(0x11143ca4); cpu.call(t);
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x11143dd0; continue; }
  pc = 0x11143caf; continue;
 }
 0x11143caf => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x112ce7c4u32) & 0x0u32; cpu.w32(0x112ce7c4u32, v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x112ce6c0u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), cpu.esi); }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.ebx; cpu.w32(0x112ce598u32, v); }
  if (cpu.cf || cpu.zf) { pc = 0x11143dbd; continue; }
  pc = 0x11143cd2; continue;
 }
 0x11143cd2 => {
  { cpu.sub8(cpu.r8(0xffffffeeu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11143d98; continue; }
  pc = 0x11143cdc; continue;
 }
 0x11143cdc => {
  { let v: u32 = 0xffffffefu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11143cdf; continue;
 }
 0x11143cdf => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11143d98; continue; }
  pc = 0x11143ce9; continue;
 }
 0x11143ce9 => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  pc = 0x11143cf0; continue;
 }
 0x11143cf0 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11143d8c; continue; }
  pc = 0x11143cf8; continue;
 }
 0x11143cf8 => {
  { let v: u8 = cpu.r8(0x112ce6c1u32.wrapping_add(cpu.eax)) | 0x4u8; cpu.w8(0x112ce6c1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11143cf0; continue;
 }
 0x11143d02 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x112ce6c0u32; cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.esi = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.shl32(cpu.esi, 4u32); cpu.esi = v; }
  { cpu.stos(1, false); }
  { let v: u32 = 0x1118c698u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x11143d1f; continue;
 }
 0x11143d1f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  if cpu.zf { pc = 0x11143d52; continue; }
  pc = 0x11143d26; continue;
 }
 0x11143d26 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11143d52; continue; }
  pc = 0x11143d2d; continue;
 }
 0x11143d2d => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11143d4b; continue; }
  pc = 0x11143d37; continue;
 }
 0x11143d37 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1118c680u32.wrapping_add(cpu.edx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x11143d40; continue;
 }
 0x11143d40 => {
  { let v: u8 = cpu.r8(0x112ce6c1u32.wrapping_add(cpu.eax)) | (cpu.edx as u8); cpu.w8(0x112ce6c1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x11143d40; continue; }
  pc = 0x11143d4b; continue;
 }
 0x11143d4b => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x11143d26; continue; }
  pc = 0x11143d52; continue;
 }
 0x11143d52 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4u32); }
  if cpu.cf { pc = 0x11143d1f; continue; }
  pc = 0x11143d5e; continue;
 }
 0x11143d5e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x112ce5acu32, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce598u32, v); }
  cpu.push(0x11143d76); f_11143e44(cpu);
  { let v: u32 = 0x1118c68cu32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v: u32 = 0x112ce5a0u32; cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce7c4u32, v); }
  { cpu.movs(4, false); }
  pc = 0x11143dde; continue;
 }
 0x11143d8c => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { pc = 0x11143cdf; continue; }
  pc = 0x11143d98; continue;
 }
 0x11143d98 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11143d9a; continue;
 }
 0x11143d9a => {
  { let v: u8 = cpu.r8(0x112ce6c1u32.wrapping_add(cpu.eax)) | 0x8u8; cpu.w8(0x112ce6c1u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffu32); }
  if cpu.cf { pc = 0x11143d9a; continue; }
  pc = 0x11143da9; continue;
 }
 0x11143da9 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11143daf); f_11143e44(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce7c4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x112ce5acu32, v); }
  pc = 0x11143dc4; continue;
 }
 0x11143dbd => {
  { let v: u32 = cpu.r32(0x112ce5acu32) & 0x0u32; cpu.w32(0x112ce5acu32, v); }
  pc = 0x11143dc4; continue;
 }
 0x11143dc4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x112ce5a0u32; cpu.edi = v; }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  pc = 0x11143dde; continue;
 }
 0x11143dd0 => {
  { cpu.sub32(cpu.r32(0x112cdfacu32), 0x0u32); }
  if cpu.zf { pc = 0x11143de8; continue; }
  pc = 0x11143dd9; continue;
 }
 0x11143dd9 => {
  cpu.push(0x11143dde); f_11143e77(cpu);
  pc = 0x11143dde; continue;
 }
 0x11143dde => {
  cpu.push(0x11143de3); f_11143ea0(cpu);
  pc = 0x11143c74; continue;
 }
 0x11143de8 => {
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x11143deb; continue;
 }
 0x11143deb => {
  { let v = 0x19u32; cpu.push(v); }
  cpu.push(0x11143df2); f_1113ea9a(cpu);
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
pub fn f_11143dfa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143dfa); }
 let mut pc: u32 = 0x11143dfa;
 loop { match pc {
 0x11143dfa => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112cdfacu32) & 0x0u32; cpu.w32(0x112cdfacu32, v); }
  { cpu.sub32(cpu.eax, 0xfffffffeu32); }
  if !cpu.zf { pc = 0x11143e1a; continue; }
  pc = 0x11143e0a; continue;
 }
 0x11143e0a => {
  { let v: u32 = 0x1u32; cpu.w32(0x112cdfacu32, v); }
  pc = cpu.r32(0x111530e4u32); continue;
 }
 0x11143e1a => {
  { cpu.sub32(cpu.eax, 0xfffffffdu32); }
  if !cpu.zf { pc = 0x11143e2f; continue; }
  pc = 0x11143e1f; continue;
 }
 0x11143e1f => {
  { let v: u32 = 0x1u32; cpu.w32(0x112cdfacu32, v); }
  pc = cpu.r32(0x111530e0u32); continue;
 }
 0x11143e2f => {
  { cpu.sub32(cpu.eax, 0xfffffffcu32); }
  if !cpu.zf { pc = 0x11143e43; continue; }
  pc = 0x11143e34; continue;
 }
 0x11143e34 => {
  { let v: u32 = cpu.r32(0x112cde28u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x112cdfacu32, v); }
  pc = 0x11143e43; continue;
 }
 0x11143e43 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143e44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143e44); }
 let mut pc: u32 = 0x11143e44;
 loop { match pc {
 0x11143e44 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x3a4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11143e71; continue; }
  pc = 0x11143e4f; continue;
 }
 0x11143e4f => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11143e6b; continue; }
  pc = 0x11143e54; continue;
 }
 0x11143e54 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0xdu32); cpu.eax = v; }
  if cpu.zf { pc = 0x11143e65; continue; }
  pc = 0x11143e59; continue;
 }
 0x11143e59 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11143e5f; continue; }
  pc = 0x11143e5c; continue;
 }
 0x11143e5c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11143e5f => {
  { let v: u32 = 0x404u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11143e65 => {
  { let v: u32 = 0x412u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11143e6b => {
  { let v: u32 = 0x804u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11143e71 => {
  { let v: u32 = 0x411u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143e77(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143e77); }
 let mut pc: u32 = 0x11143e77;
 loop { match pc {
 0x11143e77 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x112ce6c0u32; cpu.edi = v; }
  { cpu.stos(4, true); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x112ce5a0u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce598u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce5acu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x112ce7c4u32, v); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11143ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11143ea0); }
 let mut pc: u32 = 0x11143ea0;
 loop { match pc {
 0x11143ea0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x514u32); cpu.esp = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x112ce598u32); cpu.push(v); }
  let t = cpu.r32(0x111530dcu32); cpu.push(0x11143eba); cpu.call(t);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x11143fd9; continue; }
  pc = 0x11143ec3; continue;
 }
 0x11143ec3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x11143eca; continue;
 }
 0x11143eca => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x11143eca; continue; }
  pc = 0x11143ed6; continue;
 }
 0x11143ed6 => {
  { let v: u8 = cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x20u8; cpu.w8(0xfffffeecu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x11143f1b; continue; }
  pc = 0x11143ee4; continue;
 }
 0x11143ee4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffff3u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  pc = 0x11143ee9; continue;
 }
 0x11143ee9 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11143f10; continue; }
  pc = 0x11143ef3; continue;
 }
 0x11143ef3 => {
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
  pc = 0x11143f10; continue;
 }
 0x11143f10 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x11143ee9; continue; }
  pc = 0x11143f19; continue;
 }
 0x11143f19 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x11143f1b; continue;
 }
 0x11143f1b => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x112ce7c4u32); cpu.push(v); }
  { let v = cpu.r32(0x112ce598u32); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11143f3f); f_11141f79(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffdecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x112ce598u32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x112ce7c4u32); cpu.push(v); }
  cpu.push(0x11143f63); f_1113f6d8(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffcecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.r32(0x112ce598u32); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x200u32; cpu.push(v); }
  { let v = cpu.r32(0x112ce7c4u32); cpu.push(v); }
  cpu.push(0x11143f8b); f_1113f6d8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x5cu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11143f96; continue;
 }
 0x11143f96 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { pc = 0x11143fb4; continue; }
  pc = 0x11143f9e; continue;
 }
 0x11143f9e => {
  { let v: u8 = cpu.r8(0x112ce6c1u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0x112ce6c1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffdecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x11143fac; continue;
 }
 0x11143fac => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x112ce5c0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11143fd0; continue;
 }
 0x11143fb4 => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x11143fc9; continue; }
  pc = 0x11143fb9; continue;
 }
 0x11143fb9 => {
  { let v: u8 = cpu.r8(0x112ce6c1u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0x112ce6c1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xfffffcecu32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x11143fac; continue;
 }
 0x11143fc9 => {
  { let v: u8 = cpu.r8(0x112ce5c0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x112ce5c0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11143fd0; continue;
 }
 0x11143fd0 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x11143f96; continue; }
  pc = 0x11143fd7; continue;
 }
 0x11143fd7 => {
  pc = 0x11144022; continue;
 }
 0x11143fd9 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.esi = v; }
  pc = 0x11143fe0; continue;
 }
 0x11143fe0 => {
  { cpu.sub32(cpu.eax, 0x41u32); }
  if cpu.cf { pc = 0x11143ffe; continue; }
  pc = 0x11143fe5; continue;
 }
 0x11143fe5 => {
  { cpu.sub32(cpu.eax, 0x5au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11143ffe; continue; }
  pc = 0x11143fea; continue;
 }
 0x11143fea => {
  { let v: u8 = cpu.r8(0x112ce6c1u32.wrapping_add(cpu.eax)) | 0x10u8; cpu.w8(0x112ce6c1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x11143ff6; continue;
 }
 0x11143ff6 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x112ce5c0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1114401d; continue;
 }
 0x11143ffe => {
  { cpu.sub32(cpu.eax, 0x61u32); }
  if cpu.cf { pc = 0x11144016; continue; }
  pc = 0x11144003; continue;
 }
 0x11144003 => {
  { cpu.sub32(cpu.eax, 0x7au32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11144016; continue; }
  pc = 0x11144008; continue;
 }
 0x11144008 => {
  { let v: u8 = cpu.r8(0x112ce6c1u32.wrapping_add(cpu.eax)) | 0x20u8; cpu.w8(0x112ce6c1u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_sub(0x20u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x11143ff6; continue;
 }
 0x11144016 => {
  { let v: u8 = cpu.r8(0x112ce5c0u32.wrapping_add(cpu.eax)) & 0x0u8; cpu.w8(0x112ce5c0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1114401d; continue;
 }
 0x1114401d => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x11143fe0; continue; }
  pc = 0x11144022; continue;
 }
 0x11144022 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144025(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144025); }
 let mut pc: u32 = 0x11144025;
 loop { match pc {
 0x11144025 => {
  { cpu.sub32(cpu.r32(0x112cf928u32), 0x0u32); }
  if !cpu.zf { pc = 0x11144040; continue; }
  pc = 0x1114402e; continue;
 }
 0x1114402e => {
  { let v = 0xfffffffdu32; cpu.push(v); }
  cpu.push(0x11144035); f_11143c4d(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x112cf928u32, v); }
  pc = 0x11144040; continue;
 }
 0x11144040 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144041(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144041); }
 let mut pc: u32 = 0x11144041;
 loop { match pc {
 0x11144041 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x112cdfb0u32), cpu.ebx); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  if !cpu.zf { pc = 0x11144090; continue; }
  pc = 0x1114404e; continue;
 }
 0x1114404e => {
  { let v = 0x11158b64u32; cpu.push(v); }
  let t = cpu.r32(0x111530e8u32); cpu.push(0x11144059); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if cpu.zf { pc = 0x111440c6; continue; }
  pc = 0x1114405f; continue;
 }
 0x1114405f => {
  { let v: u32 = cpu.r32(0x11153050u32); cpu.esi = v; }
  { let v = 0x11158b58u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1114406d); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.eax; cpu.w32(0x112cdfb0u32, v); }
  if cpu.zf { pc = 0x111440c6; continue; }
  pc = 0x11144076; continue;
 }
 0x11144076 => {
  { let v = 0x11158b48u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x1114407e); cpu.call(t);
  { let v = 0x11158b34u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x112cdfb4u32, v); }
  let t = cpu.esi; cpu.push(0x1114408b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.w32(0x112cdfb8u32, v); }
  pc = 0x11144090; continue;
 }
 0x11144090 => {
  { let v: u32 = cpu.r32(0x112cdfb4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111440af; continue; }
  pc = 0x11144099; continue;
 }
 0x11144099 => {
  let t = cpu.eax; cpu.push(0x1114409b); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x111440af; continue; }
  pc = 0x111440a1; continue;
 }
 0x111440a1 => {
  { let v: u32 = cpu.r32(0x112cdfb8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111440af; continue; }
  pc = 0x111440aa; continue;
 }
 0x111440aa => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.eax; cpu.push(0x111440ad); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x111440af; continue;
 }
 0x111440af => {
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x112cdfb0u32); cpu.push(0x111440c2); cpu.call(t);
  pc = 0x111440c2; continue;
 }
 0x111440c2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x111440c6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x111440c2; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111440ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111440ca); }
 let mut pc: u32 = 0x111440ca;
 loop { match pc {
 0x111440ca => {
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
  if cpu.zf { pc = 0x11144145; continue; }
  pc = 0x111440de; continue;
 }
 0x111440de => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11144128; continue; }
  pc = 0x111440e2; continue;
 }
 0x111440e2 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11144128; continue; }
  pc = 0x111440e7; continue;
 }
 0x111440e7 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11144128; continue; }
  pc = 0x111440ec; continue;
 }
 0x111440ec => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1114411b; continue; }
  pc = 0x111440f1; continue;
 }
 0x111440f1 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x6u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1114410e; continue; }
  pc = 0x111440f6; continue;
 }
 0x111440f6 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11144101; continue; }
  pc = 0x111440f9; continue;
 }
 0x111440f9 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11144247; continue;
 }
 0x11144101 => {
  { let v: u32 = cpu.r32(0x112cdfc4u32); cpu.ebx = v; }
  { let v: u32 = 0x112cdfc4u32; cpu.edi = v; }
  pc = 0x11144150; continue;
 }
 0x1114410e => {
  { let v: u32 = cpu.r32(0x112cdfc0u32); cpu.ebx = v; }
  { let v: u32 = 0x112cdfc0u32; cpu.edi = v; }
  pc = 0x11144150; continue;
 }
 0x1114411b => {
  { let v: u32 = cpu.r32(0x112cdfc8u32); cpu.ebx = v; }
  { let v: u32 = 0x112cdfc8u32; cpu.edi = v; }
  pc = 0x11144150; continue;
 }
 0x11144128 => {
  cpu.push(0x1114412d); f_1113bcd1(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1114413a); f_1114424c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  pc = 0x11144162; continue;
 }
 0x11144145 => {
  { let v: u32 = cpu.r32(0x112cdfbcu32); cpu.ebx = v; }
  { let v: u32 = 0x112cdfbcu32; cpu.edi = v; }
  pc = 0x11144150; continue;
 }
 0x11144150 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1114415e); f_1113ea39(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11144162; continue;
 }
 0x11144162 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if !cpu.zf { pc = 0x1114417d; continue; }
  pc = 0x11144167; continue;
 }
 0x11144167 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11144245; continue; }
  pc = 0x11144171; continue;
 }
 0x11144171 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11144177); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11144245; continue;
 }
 0x1114417d => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.zf { pc = 0x11144197; continue; }
  pc = 0x11144183; continue;
 }
 0x11144183 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x11144190; continue; }
  pc = 0x11144188; continue;
 }
 0x11144188 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1114418f); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11144190; continue;
 }
 0x11144190 => {
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x11144197); f_1113b16c(cpu);
  pc = 0x11144197; continue;
 }
 0x11144197 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x111441a9; continue; }
  pc = 0x1114419f; continue;
 }
 0x1114419f => {
  { cpu.sub32(cpu.eax, 0xbu32); }
  if cpu.zf { pc = 0x111441a9; continue; }
  pc = 0x111441a4; continue;
 }
 0x111441a4 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if !cpu.zf { pc = 0x111441c4; continue; }
  pc = 0x111441a9; continue;
 }
 0x111441a9 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x11144200; continue; }
  pc = 0x111441b7; continue;
 }
 0x111441b7 => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x8cu32; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111441c4; continue;
 }
 0x111441c4 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if !cpu.zf { pc = 0x11144200; continue; }
  pc = 0x111441c9; continue;
 }
 0x111441c9 => {
  { let v: u32 = cpu.r32(0x1118c368u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1118c36cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11144202; continue; }
  pc = 0x111441da; continue;
 }
 0x111441da => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  pc = 0x111441e0; continue;
 }
 0x111441e0 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))) & 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x1118c368u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1118c36cu32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x111441e0; continue; }
  pc = 0x111441fe; continue;
 }
 0x111441fe => {
  pc = 0x11144202; continue;
 }
 0x11144200 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11144202; continue;
 }
 0x11144202 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11144210; continue; }
  pc = 0x11144208; continue;
 }
 0x11144208 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1114420f); f_1113ea9a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11144210; continue;
 }
 0x11144210 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x8u32); }
  if !cpu.zf { pc = 0x11144221; continue; }
  pc = 0x11144216; continue;
 }
 0x11144216 => {
  { let v = cpu.r32(0x58u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x1114421d); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11144233; continue;
 }
 0x11144221 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.ebx; cpu.push(0x11144226); cpu.call(t);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0xbu32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.zf { pc = 0x11144233; continue; }
  pc = 0x1114422d; continue;
 }
 0x1114422d => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x4u32); }
  if !cpu.zf { pc = 0x11144245; continue; }
  pc = 0x11144233; continue;
 }
 0x11144233 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x8u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.esi), v); }
  if !cpu.zf { pc = 0x11144245; continue; }
  pc = 0x1114423f; continue;
 }
 0x1114423f => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144245; continue;
 }
 0x11144245 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11144247; continue;
 }
 0x11144247 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1114424c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114424c); }
 let mut pc: u32 = 0x1114424c;
 loop { match pc {
 0x1114424c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1118c374u32); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edx)), cpu.esi); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  if cpu.zf { pc = 0x11144275; continue; }
  pc = 0x11144263; continue;
 }
 0x11144263 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x11144269; continue;
 }
 0x11144269 => {
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.cf { pc = 0x11144275; continue; }
  pc = 0x11144270; continue;
 }
 0x11144270 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.esi); }
  if !cpu.zf { pc = 0x11144269; continue; }
  pc = 0x11144275; continue;
 }
 0x11144275 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x11144284; continue; }
  pc = 0x1114427f; continue;
 }
 0x1114427f => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), cpu.esi); }
  if cpu.zf { pc = 0x11144286; continue; }
  pc = 0x11144284; continue;
 }
 0x11144284 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11144286; continue;
 }
 0x11144286 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144289(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144289); }
 let mut pc: u32 = 0x11144289;
 loop { match pc {
 0x11144289 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.cf { pc = 0x1114429f; continue; }
  pc = 0x1114429b; continue;
 }
 0x1114429b => {
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if !cpu.cf { pc = 0x111442a2; continue; }
  pc = 0x1114429f; continue;
 }
 0x1114429f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x111442a2; continue;
 }
 0x111442a2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111442aa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111442aa); }
 let mut pc: u32 = 0x111442aa;
 loop { match pc {
 0x111442aa => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x111442be); f_11144289(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111442dc; continue; }
  pc = 0x111442c5; continue;
 }
 0x111442c5 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x111442d2); f_11144289(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111442dc; continue; }
  pc = 0x111442d9; continue;
 }
 0x111442d9 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x111442dc; continue;
 }
 0x111442dc => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x111442ea); f_11144289(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x111442f4; continue; }
  pc = 0x111442f1; continue;
 }
 0x111442f1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x111442f4; continue;
 }
 0x111442f4 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x11144302); f_11144289(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144308(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144308); }
 let mut pc: u32 = 0x11144308;
 loop { match pc {
 0x11144308 => {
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
pub fn f_11144336(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144336); }
 let mut pc: u32 = 0x11144336;
 loop { match pc {
 0x11144336 => {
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
pub fn f_11144363(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144363); }
 let mut pc: u32 = 0x11144363;
 loop { match pc {
 0x11144363 => {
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
  if (cpu.cf || cpu.zf) { pc = 0x111443d7; continue; }
  pc = 0x11144386; continue;
 }
 0x11144386 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1114438a; continue;
 }
 0x1114438a => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.movs(4, false); }
  cpu.push(0x11144398); f_11144308(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1114439e); f_11144308(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111443a8); f_111442aa(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111443ae); f_11144308(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x111443c9); f_111442aa(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1114438a; continue; }
  pc = 0x111443d4; continue;
 }
 0x111443d4 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x111443d7; continue;
 }
 0x111443d7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x11144404; continue; }
  pc = 0x111443dc; continue;
 }
 0x111443dc => {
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
  pc = 0x111443d7; continue;
 }
 0x11144404 => {
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  pc = 0x11144409; continue;
 }
 0x11144409 => {
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.esi); }
  if !cpu.zf { pc = 0x1114441e; continue; }
  pc = 0x1114440e; continue;
 }
 0x1114440e => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11144414); f_11144308(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11144409; continue;
 }
 0x1114441e => {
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
pub fn f_1114442a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1114442a); }
 let mut pc: u32 = 0x1114442a;
 loop { match pc {
 0x1114442a => {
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
  if cpu.zf { pc = 0x1114448c; continue; }
  pc = 0x11144486; continue;
 }
 0x11144486 => {
  { let v: u8 = 0x2du8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11144490; continue;
 }
 0x1114448c => {
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11144490; continue;
 }
 0x11144490 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if !cpu.zf { pc = 0x111444b6; continue; }
  pc = 0x11144498; continue;
 }
 0x11144498 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x111444b6; continue; }
  pc = 0x1114449c; continue;
 }
 0x1114449c => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { pc = 0x111444b6; continue; }
  pc = 0x111444a1; continue;
 }
 0x111444a1 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x111446b4; continue;
 }
 0x111444b6 => {
  { cpu.sub16((cpu.edx as u16), (cpu.esi as u16)); }
  if !cpu.zf { pc = 0x11144535; continue; }
  pc = 0x111444bb; continue;
 }
 0x111444bb => {
  { let v: u32 = 0x80000000u32; cpu.eax = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x111444cf; continue; }
  pc = 0x111444c9; continue;
 }
 0x111444c9 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x111444de; continue; }
  pc = 0x111444cf; continue;
 }
 0x111444cf => {
  { cpu.and32(cpu.edi, 0x40000000u32); }
  if !cpu.zf { pc = 0x111444de; continue; }
  pc = 0x111444d7; continue;
 }
 0x111444d7 => {
  { let v = 0x11158b88u32; cpu.push(v); }
  pc = 0x11144524; continue;
 }
 0x111444de => {
  { cpu.and16((cpu.ecx as u16), (cpu.ecx as u16)); }
  if cpu.zf { pc = 0x111444f8; continue; }
  pc = 0x111444e3; continue;
 }
 0x111444e3 => {
  { cpu.sub32(cpu.edi, 0xc0000000u32); }
  if !cpu.zf { pc = 0x111444f8; continue; }
  pc = 0x111444eb; continue;
 }
 0x111444eb => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1114451f; continue; }
  pc = 0x111444f1; continue;
 }
 0x111444f1 => {
  { let v = 0x11158b80u32; cpu.push(v); }
  pc = 0x11144507; continue;
 }
 0x111444f8 => {
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x1114451f; continue; }
  pc = 0x111444fc; continue;
 }
 0x111444fc => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1114451f; continue; }
  pc = 0x11144502; continue;
 }
 0x11144502 => {
  { let v = 0x11158b78u32; cpu.push(v); }
  pc = 0x11144507; continue;
 }
 0x11144507 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144510); f_11141b90(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x5u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11144516; continue;
 }
 0x11144516 => {
  { let v: u32 = cpu.and32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1114468d; continue;
 }
 0x1114451f => {
  { let v = 0x11158b70u32; cpu.push(v); }
  pc = 0x11144524; continue;
 }
 0x11144524 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1114452d); f_11141b90(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = 0x6u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11144516; continue;
 }
 0x11144535 => {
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
  cpu.push(0x1114457b); f_11144b1b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub16(cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)), 0x3fffu16); }
  if cpu.cf { pc = 0x11144596; continue; }
  pc = 0x11144586; continue;
 }
 0x11144586 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144594); f_111448fb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11144596; continue;
 }
 0x11144596 => {
  { cpu.and8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), 0x1u8); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x111445b0; continue; }
  pc = 0x1114459f; continue;
 }
 0x1114459f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = (cpu.esi as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x111445b3; continue; }
  pc = 0x111445ab; continue;
 }
 0x111445ab => {
  pc = 0x111444a1; continue;
 }
 0x111445b0 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x111445b3; continue;
 }
 0x111445b3 => {
  { cpu.sub32(cpu.edi, 0x15u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111445bb; continue; }
  pc = 0x111445b8; continue;
 }
 0x111445b8 => {
  { let v = 0x15u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x111445bb; continue;
 }
 0x111445bb => {
  { let v: u32 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(0x3ffeu32); cpu.esi = v; }
  { let v: u16 = cpu.r16(0xfffffffau32.wrapping_add(cpu.ebp)) & 0x0u16; cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x111445d1; continue;
 }
 0x111445d1 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111445da); f_11144308(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x111445d1; continue; }
  pc = 0x111445e0; continue;
 }
 0x111445e0 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x111445fb; continue; }
  pc = 0x111445e4; continue;
 }
 0x111445e4 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.esi, 0xffu32); cpu.esi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x111445fb; continue; }
  pc = 0x111445ee; continue;
 }
 0x111445ee => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111445f7); f_11144336(cpu);
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x111445ee; continue; }
  pc = 0x111445fb; continue;
 }
 0x111445fb => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11144658; continue; }
  pc = 0x11144608; continue;
 }
 0x11144608 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1114460b; continue;
 }
 0x1114460b => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(4, false); }
  cpu.push(0x1114461d); f_11144308(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144626); f_11144308(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144633); f_111442aa(cpu);
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1114463c); f_11144308(cpu);
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0xfffffffbu32.wrapping_add(cpu.ebp)) & 0x0u8; cpu.w8(0xfffffffbu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x30u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.w32(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x14u32.wrapping_add(cpu.ebp))); cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1114460b; continue; }
  pc = 0x11144655; continue;
 }
 0x11144655 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11144658; continue;
 }
 0x11144658 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub8((cpu.ecx as u8), 0x35u8); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x11144695; continue; }
  pc = 0x11144665; continue;
 }
 0x11144665 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x11144678; continue; }
  pc = 0x11144669; continue;
 }
 0x11144669 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x39u8); }
  if !cpu.zf { pc = 0x11144674; continue; }
  pc = 0x1114466e; continue;
 }
 0x1114466e => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x11144665; continue;
 }
 0x11144674 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1114467c; continue; }
  pc = 0x11144678; continue;
 }
 0x11144678 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.ebx))); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1114467c; continue;
 }
 0x1114467c => {
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1114467e; continue;
 }
 0x1114467e => {
  { let v: u8 = (cpu.eax as u8).wrapping_sub((cpu.ebx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_sub(0x3u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1))), 0x0u8); cpu.w8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x1114468d; continue;
 }
 0x1114468d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11144690; continue;
 }
 0x11144690 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11144695 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x111446a5; continue; }
  pc = 0x11144699; continue;
 }
 0x11144699 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x30u8); }
  if !cpu.zf { pc = 0x111446a1; continue; }
  pc = 0x1114469e; continue;
 }
 0x1114469e => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x11144695; continue;
 }
 0x111446a1 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.cf { pc = 0x1114467e; continue; }
  pc = 0x111446a5; continue;
 }
 0x111446a5 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) & 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x20u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x111446b4; continue;
 }
 0x111446b4 => {
  { let v: u8 = cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.ebx)), 0x0u8); cpu.w8(0x5u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x11144690; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111446bd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111446bd); }
 let mut pc: u32 = 0x111446bd;
 loop { match pc {
 0x111446bd => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x112ce8e0u32)); }
  if !cpu.cf { pc = 0x1114470a; continue; }
  pc = 0x111446ca; continue;
 }
 0x111446ca => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x1u8); }
  if cpu.zf { pc = 0x1114470a; continue; }
  pc = 0x111446e5; continue;
 }
 0x111446e5 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111446ec); f_111428fc(cpu);
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x111446fa); f_11144722(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x11144702); f_1114295b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1114470a => {
  cpu.push(0x1114470f); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1114471a); f_1114260f(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) & 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144722(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144722); }
 let mut pc: u32 = 0x11144722;
 loop { match pc {
 0x11144722 => {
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
  if cpu.zf { pc = 0x111448f4; continue; }
  pc = 0x1114473e; continue;
 }
 0x1114473e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x111448f4; continue; }
  pc = 0x1114476b; continue;
 }
 0x1114476b => {
  { cpu.and8((cpu.ecx as u8), 0x48u8); }
  if cpu.zf { pc = 0x1114478d; continue; }
  pc = 0x11144770; continue;
 }
 0x11144770 => {
  { let v: u8 = cpu.r8(0x5u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if cpu.zf { pc = 0x1114478d; continue; }
  pc = 0x11144777; continue;
 }
 0x11144777 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0xau8; cpu.w8(0x5u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x1114478d; continue;
 }
 0x1114478d => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x111530ecu32); cpu.push(0x111447a2); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x111447df; continue; }
  pc = 0x111447a6; continue;
 }
 0x111447a6 => {
  let t = cpu.r32(0x1115304cu32); cpu.push(0x111447ac); cpu.call(t);
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x111447c7; continue; }
  pc = 0x111447b3; continue;
 }
 0x111447b3 => {
  cpu.push(0x111447b8); f_11142606(cpu);
  { let v: u32 = 0x9u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x111447c3); f_1114260f(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x111447d7; continue;
 }
 0x111447c7 => {
  { cpu.sub32(cpu.eax, 0x6du32); }
  if cpu.zf { pc = 0x111448f4; continue; }
  pc = 0x111447d0; continue;
 }
 0x111447d0 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x111447d6); f_11142593(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x111447d7; continue;
 }
 0x111447d7 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x111448f6; continue;
 }
 0x111447df => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edx); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { pc = 0x111448ef; continue; }
  pc = 0x111447f7; continue;
 }
 0x111447f7 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11144804; continue; }
  pc = 0x111447fb; continue;
 }
 0x111447fb => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0xau8); }
  if !cpu.zf { pc = 0x11144804; continue; }
  pc = 0x11144800; continue;
 }
 0x11144800 => {
  { let v: u8 = (cpu.eax as u8) | 0x4u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11144806; continue;
 }
 0x11144804 => {
  { let v: u8 = (cpu.eax as u8) & 0xfbu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11144806; continue;
 }
 0x11144806 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.cf { pc = 0x111448e9; continue; }
  pc = 0x1114481e; continue;
 }
 0x1114481e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x1au8); }
  if cpu.zf { pc = 0x111448d9; continue; }
  pc = 0x1114482b; continue;
 }
 0x1114482b => {
  { cpu.sub8((cpu.eax as u8), 0xdu8); }
  if cpu.zf { pc = 0x1114483a; continue; }
  pc = 0x1114482f; continue;
 }
 0x1114482f => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111448cb; continue;
 }
 0x1114483a => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.cf { pc = 0x11144858; continue; }
  pc = 0x11144840; continue;
 }
 0x11144840 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0xau8); }
  if !cpu.zf { pc = 0x1114484f; continue; }
  pc = 0x11144849; continue;
 }
 0x11144849 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111448ad; continue;
 }
 0x1114484f => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111448cb; continue;
 }
 0x11144858 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  let t = cpu.r32(0x111530ecu32); cpu.push(0x11144872); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11144880; continue; }
  pc = 0x11144876; continue;
 }
 0x11144876 => {
  let t = cpu.r32(0x1115304cu32); cpu.push(0x1114487c); cpu.call(t);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x111448c7; continue; }
  pc = 0x11144880; continue;
 }
 0x11144880 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x111448c7; continue; }
  pc = 0x11144886; continue;
 }
 0x11144886 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))), 0x48u8); }
  if cpu.zf { pc = 0x111448a2; continue; }
  pc = 0x1114488f; continue;
 }
 0x1114488f => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if cpu.zf { pc = 0x111448ad; continue; }
  pc = 0x11144896; continue;
 }
 0x11144896 => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x5u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  pc = 0x111448cb; continue;
 }
 0x111448a2 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x111448b2; continue; }
  pc = 0x111448a7; continue;
 }
 0x111448a7 => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if !cpu.zf { pc = 0x111448b2; continue; }
  pc = 0x111448ad; continue;
 }
 0x111448ad => {
  { let v: u8 = 0xau8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x111448ca; continue;
 }
 0x111448b2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x111448be); f_1114103e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if cpu.zf { pc = 0x111448cb; continue; }
  pc = 0x111448c7; continue;
 }
 0x111448c7 => {
  { let v: u8 = 0xdu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x111448ca; continue;
 }
 0x111448ca => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x111448cb; continue;
 }
 0x111448cb => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.cf { pc = 0x1114481e; continue; }
  pc = 0x111448d7; continue;
 }
 0x111448d7 => {
  pc = 0x111448e9; continue;
 }
 0x111448d9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x40u8); }
  if !cpu.zf { pc = 0x111448e9; continue; }
  pc = 0x111448e5; continue;
 }
 0x111448e5 => {
  { let v: u8 = (cpu.eax as u8) | 0x2u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x111448e9; continue;
 }
 0x111448e9 => {
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111448ef; continue;
 }
 0x111448ef => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x111448f6; continue;
 }
 0x111448f4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x111448f6; continue;
 }
 0x111448f6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_111448fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x111448fb); }
 let mut pc: u32 = 0x111448fb;
 loop { match pc {
 0x111448fb => {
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
  if !cpu.cf { pc = 0x11144afb; continue; }
  pc = 0x11144943; continue;
 }
 0x11144943 => {
  { cpu.sub16((cpu.ecx as u16), 0x7fffu16); }
  if !cpu.cf { pc = 0x11144afb; continue; }
  pc = 0x1114494e; continue;
 }
 0x1114494e => {
  { cpu.sub16((cpu.edx as u16), 0xbffdu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11144afb; continue; }
  pc = 0x11144959; continue;
 }
 0x11144959 => {
  { cpu.sub16((cpu.edx as u16), 0x3fbfu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11144964; continue; }
  pc = 0x11144960; continue;
 }
 0x11144960 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1114499e; continue;
 }
 0x11144964 => {
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  { let v: u32 = 0x7fffffffu32; cpu.edx = v; }
  if !cpu.zf { pc = 0x11144986; continue; }
  pc = 0x1114496e; continue;
 }
 0x1114496e => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), cpu.edx); }
  if !cpu.zf { pc = 0x11144986; continue; }
  pc = 0x11144976; continue;
 }
 0x11144976 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x11144988; continue; }
  pc = 0x1114497d; continue;
 }
 0x1114497d => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.eax); }
  if !cpu.zf { pc = 0x11144988; continue; }
  pc = 0x11144981; continue;
 }
 0x11144981 => {
  pc = 0x11144af5; continue;
 }
 0x11144986 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11144988; continue;
 }
 0x11144988 => {
  { cpu.sub16((cpu.ecx as u16), (cpu.eax as u16)); }
  if !cpu.zf { pc = 0x111449ab; continue; }
  pc = 0x1114498d; continue;
 }
 0x1114498d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x111449ab; continue; }
  pc = 0x11144995; continue;
 }
 0x11144995 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x111449ab; continue; }
  pc = 0x1114499a; continue;
 }
 0x1114499a => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.eax); }
  if !cpu.zf { pc = 0x111449ab; continue; }
  pc = 0x1114499e; continue;
 }
 0x1114499e => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144b16; continue;
 }
 0x111449ab => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x5u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x111449bb; continue;
 }
 0x111449bb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11144a0f; continue; }
  pc = 0x111449c6; continue;
 }
 0x111449c6 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x111449d7; continue;
 }
 0x111449d7 => {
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
  cpu.push(0x111449f5); f_11144289(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11144a02; continue; }
  pc = 0x111449fc; continue;
 }
 0x111449fc => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.eax))); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11144a02; continue;
 }
 0x11144a02 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)).wrapping_sub(0x2u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x111449d7; continue; }
  pc = 0x11144a0f; continue;
 }
 0x11144a0f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x111449bb; continue; }
  pc = 0x11144a1f; continue;
 }
 0x11144a1f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xc002u32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11144a52; continue; }
  pc = 0x11144a2d; continue;
 }
 0x11144a2d => {
  { cpu.and8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x11144a4b; continue; }
  pc = 0x11144a33; continue;
 }
 0x11144a33 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144a3c); f_11144308(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11144a2d; continue; }
  pc = 0x11144a4b; continue;
 }
 0x11144a4b => {
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11144a8b; continue; }
  pc = 0x11144a52; continue;
 }
 0x11144a52 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffu32); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if (cpu.sf == cpu.of) { pc = 0x11144a8b; continue; }
  pc = 0x11144a60; continue;
 }
 0x11144a60 => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x11144a6b; continue;
 }
 0x11144a6b => {
  { cpu.and8(cpu.r8(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x11144a74; continue; }
  pc = 0x11144a71; continue;
 }
 0x11144a71 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11144a74; continue;
 }
 0x11144a74 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144a7d); f_11144336(cpu);
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11144a6b; continue; }
  pc = 0x11144a81; continue;
 }
 0x11144a81 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11144a8b; continue; }
  pc = 0x11144a87; continue;
 }
 0x11144a87 => {
  { let v: u8 = cpu.r8(0xffffffdcu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11144a8b; continue;
 }
 0x11144a8b => {
  { cpu.sub16(cpu.r16(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x8000u16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11144aa2; continue; }
  pc = 0x11144a93; continue;
 }
 0x11144a93 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1ffffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x18000u32); }
  if !cpu.zf { pc = 0x11144ad7; continue; }
  pc = 0x11144aa2; continue;
 }
 0x11144aa2 => {
  { cpu.sub32(cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x11144ad4; continue; }
  pc = 0x11144aa8; continue;
 }
 0x11144aa8 => {
  { let v: u32 = cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffdeu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x11144acf; continue; }
  pc = 0x11144ab2; continue;
 }
 0x11144ab2 => {
  { let v: u32 = cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp)) & 0x0u32; cpu.w32(0xffffffe2u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub16(cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp)), 0xffffu16); }
  if !cpu.zf { pc = 0x11144ac9; continue; }
  pc = 0x11144abe; continue;
 }
 0x11144abe => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x8000u16; cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11144ad7; continue;
 }
 0x11144ac9 => {
  { let v: u16 = cpu.inc16(cpu.r16(0xffffffe6u32.wrapping_add(cpu.ebp))); cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11144ad7; continue;
 }
 0x11144acf => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe2u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11144ad7; continue;
 }
 0x11144ad4 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffdeu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffdeu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11144ad7; continue;
 }
 0x11144ad7 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub16((cpu.eax as u16), 0x7fffu16); }
  if !cpu.cf { pc = 0x11144afb; continue; }
  pc = 0x11144ae0; continue;
 }
 0x11144ae0 => {
  { let v: u16 = cpu.r16(0xffffffdeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144af5; continue;
 }
 0x11144af5 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xau32.wrapping_add(cpu.esi), v); }
  pc = 0x11144b16; continue;
 }
 0x11144afb => {
  { let v: u16 = cpu.neg16((cpu.edi as u16)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.edi, cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)) & 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi & 0x80000000u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x7fff8000u32); cpu.edi = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x11144b16; continue;
 }
 0x11144b16 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144b1b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144b1b); }
 let mut pc: u32 = 0x11144b1b;
 loop { match pc {
 0x11144b1b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1118c870u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x60u32); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x11144b94; continue; }
  pc = 0x11144b31; continue;
 }
 0x11144b31 => {
  if (cpu.sf == cpu.of) { pc = 0x11144b43; continue; }
  pc = 0x11144b33; continue;
 }
 0x11144b33 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1118c9d0u32; cpu.ebx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx.wrapping_sub(0x60u32); cpu.ebx = v; }
  pc = 0x11144b43; continue;
 }
 0x11144b43 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x11144b4e; continue; }
  pc = 0x11144b48; continue;
 }
 0x11144b48 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11144b4e; continue;
 }
 0x11144b4e => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if cpu.zf { pc = 0x11144b94; continue; }
  pc = 0x11144b53; continue;
 }
 0x11144b53 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x11144b55; continue;
 }
 0x11144b55 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x54u32); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 3u32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax & 0x7u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x11144b8d; continue; }
  pc = 0x11144b66; continue;
 }
 0x11144b66 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))), 0x8000u16); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.esi = v; }
  if cpu.cf { pc = 0x11144b80; continue; }
  pc = 0x11144b74; continue;
 }
 0x11144b74 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { cpu.movs(4, false); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff6u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  pc = 0x11144b80; continue;
 }
 0x11144b80 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11144b89); f_111448fb(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11144b8d; continue;
 }
 0x11144b8d => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), cpu.ecx); }
  if !cpu.zf { pc = 0x11144b55; continue; }
  pc = 0x11144b92; continue;
 }
 0x11144b92 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11144b94; continue;
 }
 0x11144b94 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144b97(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144b97); }
 let mut pc: u32 = 0x11144b97;
 loop { match pc {
 0x11144b97 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1004u32; cpu.eax = v; }
  cpu.push(0x11144ba4); f_1113a080(cpu);
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11144bb3); f_1114103e(cpu);
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x11144cb6; continue; }
  pc = 0x11144bc4; continue;
 }
 0x11144bc4 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11144bcf); f_1114103e(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11144cb6; continue; }
  pc = 0x11144bda; continue;
 }
 0x11144bda => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11144c59; continue; }
  pc = 0x11144be4; continue;
 }
 0x11144be4 => {
  { let v: u32 = 0x1000u32; cpu.ebx = v; }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144bf7); f_11141c80(cpu);
  { let v = 0x8000u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11144c04); f_11144e91(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11144c0a; continue;
 }
 0x11144c0a => {
  { cpu.sub32(cpu.edi, cpu.ebx); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if (cpu.sf == cpu.of) { pc = 0x11144c12; continue; }
  pc = 0x11144c10; continue;
 }
 0x11144c10 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x11144c12; continue;
 }
 0x11144c12 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffeffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11144c22); f_11141116(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x11144c32; continue; }
  pc = 0x11144c2a; continue;
 }
 0x11144c2a => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11144c4a; continue; }
  pc = 0x11144c30; continue;
 }
 0x11144c30 => {
  pc = 0x11144c0a; continue;
 }
 0x11144c32 => {
  cpu.push(0x11144c37); f_1114260f(cpu);
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x5u32); }
  if !cpu.zf { pc = 0x11144c47; continue; }
  pc = 0x11144c3c; continue;
 }
 0x11144c3c => {
  cpu.push(0x11144c41); f_11142606(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11144c47; continue;
 }
 0x11144c47 => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  pc = 0x11144c4a; continue;
 }
 0x11144c4a => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11144c55); f_11144e91(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11144ca1; continue;
 }
 0x11144c59 => {
  if (cpu.sf == cpu.of) { pc = 0x11144ca1; continue; }
  pc = 0x11144c5b; continue;
 }
 0x11144c5b => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11144c68); f_1114103e(cpu);
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11144c70); f_111428ba(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x111530f0u32); cpu.push(0x11144c7a); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.sbb32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x11144ca1; continue; }
  pc = 0x11144c87; continue;
 }
 0x11144c87 => {
  cpu.push(0x11144c8c); f_11142606(cpu);
  { let v: u32 = 0xdu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  let t = cpu.r32(0x1115304cu32); cpu.push(0x11144c98); cpu.call(t);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x11144c9f); f_1114260f(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x11144ca1; continue;
 }
 0x11144ca1 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11144cae); f_1114103e(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x11144cb8; continue;
 }
 0x11144cb6 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x11144cb8; continue;
 }
 0x11144cb8 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144cc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144cc0); }
 let mut pc: u32 = 0x11144cc0;
 loop { match pc {
 0x11144cc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x112cde10u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x11144d13; continue; }
  pc = 0x11144cd8; continue;
 }
 0x11144cd8 => {
  { let v: u8 = 0xffu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x11144cdc; continue;
 }
 0x11144cdc => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11144d0e; continue; }
  pc = 0x11144ce0; continue;
 }
 0x11144ce0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x11144cdc; continue; }
  pc = 0x11144cea; continue;
 }
 0x11144cea => {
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
  if cpu.zf { pc = 0x11144cdc; continue; }
  pc = 0x11144d0a; continue;
 }
 0x11144d0a => {
  { let v: u8 = cpu.sbb8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0xffu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11144d0e; continue;
 }
 0x11144d0e => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  pc = 0x11144d8b; continue;
 }
 0x11144d13 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x112ce8e8u32)); cpu.w32(0x112ce8e8u32, v); }
  { cpu.sub32(cpu.r32(0x112ce8e4u32), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11144d27; continue; }
  pc = 0x11144d23; continue;
 }
 0x11144d23 => {
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x11144d3c; continue;
 }
 0x11144d27 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x112ce8e8u32)); cpu.w32(0x112ce8e8u32, v); }
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x11144d35); f_1113ea39(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x11144d3c; continue;
 }
 0x11144d3c => {
  { let v: u32 = 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  {  }
  pc = 0x11144d44; continue;
 }
 0x11144d44 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11144d6f; continue; }
  pc = 0x11144d48; continue;
 }
 0x11144d48 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x11144d44; continue; }
  pc = 0x11144d52; continue;
 }
 0x11144d52 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11144d59); f_1113a806(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x11144d63); f_1113a806(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub8((cpu.ebx as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x11144d44; continue; }
  pc = 0x11144d6a; continue;
 }
 0x11144d6a => {
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11144d6f; continue;
 }
 0x11144d6f => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11144d7f; continue; }
  pc = 0x11144d76; continue;
 }
 0x11144d76 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x112ce8e8u32)); cpu.w32(0x112ce8e8u32, v); }
  pc = 0x11144d89; continue;
 }
 0x11144d7f => {
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x11144d86); f_1113ea9a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x11144d89; continue;
 }
 0x11144d89 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x11144d8b; continue;
 }
 0x11144d8b => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144d90); }
 let mut pc: u32 = 0x11144d90;
 loop { match pc {
 0x11144d90 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x11144e8a; continue; }
  pc = 0x11144da1; continue;
 }
 0x11144da1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x112cde10u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x11144e01; continue; }
  pc = 0x11144db3; continue;
 }
 0x11144db3 => {
  { let v: u8 = 0x41u8; cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = 0x5au8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x20u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx); cpu.ecx = v; }
  pc = 0x11144dbc; continue;
 }
 0x11144dbc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11144de5; continue; }
  pc = 0x11144dc4; continue;
 }
 0x11144dc4 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11144de5; continue; }
  pc = 0x11144dc8; continue;
 }
 0x11144dc8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8(((cpu.eax >> 8) as u8), ((cpu.ebx >> 8) as u8)); }
  if cpu.cf { pc = 0x11144dd4; continue; }
  pc = 0x11144dce; continue;
 }
 0x11144dce => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.ebx as u8)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11144dd4; continue; }
  pc = 0x11144dd2; continue;
 }
 0x11144dd2 => {
  { let v: u8 = ((cpu.eax >> 8) as u8).wrapping_add(((cpu.edx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x11144dd4; continue;
 }
 0x11144dd4 => {
  { cpu.sub8((cpu.eax as u8), ((cpu.ebx >> 8) as u8)); }
  if cpu.cf { pc = 0x11144dde; continue; }
  pc = 0x11144dd8; continue;
 }
 0x11144dd8 => {
  { cpu.sub8((cpu.eax as u8), (cpu.ebx as u8)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11144dde; continue; }
  pc = 0x11144ddc; continue;
 }
 0x11144ddc => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(((cpu.edx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11144dde; continue;
 }
 0x11144dde => {
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x11144def; continue; }
  pc = 0x11144de2; continue;
 }
 0x11144de2 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11144dbc; continue; }
  pc = 0x11144de5; continue;
 }
 0x11144de5 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x11144e8a; continue; }
  pc = 0x11144def; continue;
 }
 0x11144def => {
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  if cpu.cf { pc = 0x11144e8a; continue; }
  pc = 0x11144dfa; continue;
 }
 0x11144dfa => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = 0x11144e8a; continue;
 }
 0x11144e01 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x112ce8e8u32)); cpu.w32(0x112ce8e8u32, v); }
  { cpu.sub32(cpu.r32(0x112ce8e4u32), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11144e15; continue; }
  pc = 0x11144e11; continue;
 }
 0x11144e11 => {
  { let v = 0x0u32; cpu.push(v); }
  pc = 0x11144e2e; continue;
 }
 0x11144e15 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x112ce8e8u32)); cpu.w32(0x112ce8e8u32, v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x11144e25); f_1113ea39(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x11144e2e; continue;
 }
 0x11144e2e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.edi = v; }
  pc = 0x11144e34; continue;
 }
 0x11144e34 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11144e5f; continue; }
  pc = 0x11144e3c; continue;
 }
 0x11144e3c => {
  { let v: u32 = cpu.or32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  if cpu.zf { pc = 0x11144e5f; continue; }
  pc = 0x11144e40; continue;
 }
 0x11144e40 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11144e4a); f_1113a806(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x11144e54); f_1113a806(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x11144e65; continue; }
  pc = 0x11144e5c; continue;
 }
 0x11144e5c => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x11144e34; continue; }
  pc = 0x11144e5f; continue;
 }
 0x11144e5f => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x11144e6e; continue; }
  pc = 0x11144e65; continue;
 }
 0x11144e65 => {
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  if cpu.cf { pc = 0x11144e6e; continue; }
  pc = 0x11144e6c; continue;
 }
 0x11144e6c => {
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  pc = 0x11144e6e; continue;
 }
 0x11144e6e => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11144e7c; continue; }
  pc = 0x11144e73; continue;
 }
 0x11144e73 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x112ce8e8u32)); cpu.w32(0x112ce8e8u32, v); }
  pc = 0x11144e8a; continue;
 }
 0x11144e7c => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v = 0x13u32; cpu.push(v); }
  cpu.push(0x11144e85); f_1113ea9a(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x11144e8a; continue;
 }
 0x11144e8a => {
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
pub fn f_11144e91(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144e91); }
 let mut pc: u32 = 0x11144e91;
 loop { match pc {
 0x11144e91 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x112ce7e0u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x80u32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), cpu.esi); }
  if !cpu.zf { pc = 0x11144ec7; continue; }
  pc = 0x11144ec2; continue;
 }
 0x11144ec2 => {
  { let v: u8 = (cpu.ecx as u8) & 0x7fu8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x11144ed4; continue;
 }
 0x11144ec7 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), 0x4000u32); }
  if !cpu.zf { pc = 0x11144ee2; continue; }
  pc = 0x11144ed1; continue;
 }
 0x11144ed1 => {
  { let v: u8 = (cpu.ecx as u8) | 0x80u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x11144ed4; continue;
 }
 0x11144ed4 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u16 = (cpu.eax as u16) & 0xc000u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11144ee2 => {
  cpu.push(0x11144ee7); f_11142606(cpu);
  { let v: u32 = 0x16u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144f00); }
 let mut pc: u32 = 0x11144f00;
 loop { match pc {
 0x11144f00 => {
  pc = cpu.r32(0x11153090u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144f10); }
 let mut pc: u32 = 0x11144f10;
 loop { match pc {
 0x11144f10 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  f_11001840(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144f18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144f18); }
 let mut pc: u32 = 0x11144f18;
 loop { match pc {
 0x1113996b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11139991); f_1113b3da(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11144f18 => {
  { let v: u32 = 0x11158d40u32; cpu.eax = v; }
  pc = 0x1113996b; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144f30); }
 let mut pc: u32 = 0x11144f30;
 loop { match pc {
 0x11144f30 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11144f39); f_11065c10(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144f3b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144f3b); }
 let mut pc: u32 = 0x11144f3b;
 loop { match pc {
 0x1113996b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11139991); f_1113b3da(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11144f3b => {
  { let v: u32 = 0x11158d68u32; cpu.eax = v; }
  pc = 0x1113996b; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144f50); }
 let mut pc: u32 = 0x11144f50;
 loop { match pc {
 0x11144f50 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110fc350(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144f58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144f58); }
 let mut pc: u32 = 0x11144f58;
 loop { match pc {
 0x11144f58 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2ccu32); cpu.ecx = v; }
  f_11001840(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144f66(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144f66); }
 let mut pc: u32 = 0x11144f66;
 loop { match pc {
 0x11144f66 => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2e4u32); cpu.ecx = v; }
  f_11001840(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144f74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144f74); }
 let mut pc: u32 = 0x11144f74;
 loop { match pc {
 0x11144f74 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  f_110cbfb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11144f7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11144f7c); }
 let mut pc: u32 = 0x11144f7c;
 loop { match pc {
 0x11144f7c => {
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x2e8u32); cpu.ecx = v; }
  f_110cbfb0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
