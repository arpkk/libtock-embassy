// Varios `Timer::after` creados en la misma pasada con `timer` (relative-timer).
// Sin `eager-now` quedan en la lista `pending` y comparten una lectura del
// contador en el `flush`; con `eager-now` cada uno lee el contador al crearse.
#![no_main]
#![no_std]

use core::fmt::Write;

use libtock_embassy as libtock;
use libtock::console::Console;
use libtock::embassy_futures::join::join3;
use libtock::runtime::{set_main, stack_size};
use libtock::stats;
use libtock::timer::{self, Timer, ticks_from_millis};

extern crate libtock_debug_panic;

set_main! {main}
stack_size! {0x1000}

#[embassy_executor::task]
async fn pending_test() {
    let mut w = Console::writer();
    Timer::after(ticks_from_millis(500)).await;

    let start = timer::now();
    let _ = stats::take();
    join3(
        Timer::after(ticks_from_millis(1000)),
        Timer::after(ticks_from_millis(2000)),
        Timer::after(ticks_from_millis(3000)),
    )
    .await;
    let s = stats::take();
    let elapsed = timer::now().wrapping_sub(start) as u64;

    let modo = if cfg!(feature = "eager-now") { "eager-now" } else { "pending" };
    let _ = writeln!(
        w,
        "{modo}: {}ms, time={} set={} upcalls={} skipped={}",
        elapsed * 1000 / timer::frequency() as u64,
        s.time,
        s.set,
        s.upcalls,
        s.skipped
    );
}

fn main() {
    libtock::run(|spawner| spawner.spawn(pending_test().unwrap()))
}

/*
pending: 3000ms, time=1 set=3 upcalls=3 skipped=0
eager-now: 3000ms, time=3 set=3 upcalls=3 skipped=0
*/