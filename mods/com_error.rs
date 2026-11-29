//! `Com_Error`'s jump back to the main loop.
//!
//! The engine's errors (`Com_Error`, `fakk2.exe` 0x42d340: a map that won't
//! load, a disconnect, a dropped server) end with MSVC's `longjmp` (0x4c3264)
//! to the buffer `Com_Frame` (0x42e850) fills with `setjmp` at its start.
//! `setjmp` then returns -1 there, and `Com_Frame` returns at once: the frame
//! is abandoned and the main loop goes on with the next one, the error shown
//! in the console or a menu.
//!
//! Translated code can't come back into the middle of a function that has
//! already returned, so `longjmp` unwinds the Rust frames instead, up to
//! `Com_Frame`, which returns as the original does on that path: with the
//! stack, the registers MSVC saves, the FPU stack and the exception chain as
//! they were when it was called. A `longjmp` to any other buffer (the one
//! `Com_Init` sets, for errors during start-up) is left to the original,
//! which stops the run with a report.

use crate::code::*;
use recomp_runtime::Cpu;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

/// The buffer `Com_Frame`'s `setjmp` fills.
const FRAME_BUFFER: u32 = 0xad6560;

/// What `longjmp` unwinds with.
struct LongJump {
    buffer: u32,
}

/// `longjmp(buffer, value)`, cdecl.
pub fn f_004c3264(cpu: &mut Cpu) {
    let buffer = cpu.r32(cpu.esp + 4);
    if buffer != FRAME_BUFFER || !IN_FRAME.with(|depth| depth.get() > 0) {
        return o_004c3264(cpu);
    }
    resume_unwind(Box::new(LongJump { buffer }));
}

thread_local! {
    /// How many `Com_Frame`s are running (one, unless a frame runs another).
    static IN_FRAME: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// `Com_Frame()`, cdecl, no arguments.
pub fn f_0042e850(cpu: &mut Cpu) {
    let (esp, ebx, ebp, esi, edi, top) = (cpu.esp, cpu.ebx, cpu.ebp, cpu.esi, cpu.edi, cpu.top);
    let chain = cpu.r32(cpu.fs_base);
    IN_FRAME.with(|depth| depth.set(depth.get() + 1));
    let outcome = catch_unwind(AssertUnwindSafe(|| o_0042e850(cpu)));
    IN_FRAME.with(|depth| depth.set(depth.get() - 1));
    let Err(payload) = outcome else { return };
    match payload.downcast::<LongJump>() {
        Ok(jump) if jump.buffer == FRAME_BUFFER => {
            println!("Com_Error: back to the main loop");
            // As `ret` leaves it: the return address popped.
            cpu.esp = esp + 4;
            (cpu.ebx, cpu.ebp, cpu.esi, cpu.edi, cpu.top) = (ebx, ebp, esi, edi, top);
            cpu.w32(cpu.fs_base, chain);
            cpu.eax = 0;
        }
        Ok(jump) => resume_unwind(jump),
        Err(other) => resume_unwind(other),
    }
}
