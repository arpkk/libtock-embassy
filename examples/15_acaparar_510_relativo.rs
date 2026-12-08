#![no_main]
#![no_std]

use core::fmt::Write;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

use libtock_embassy as libtock;
use libtock::console::Console;
use libtock::runtime::{set_main, stack_size};
use libtock::timer::{self, Timer, ticks_from_millis};

type Alarm = libtock_alarm::Alarm<libtock::runtime::TockSyscalls>;

extern crate libtock_debug_panic;

set_main! {main}
stack_size! {0x1000}

const START_S: u32 = 13;
const HOG_S: u64 = 510;

static T0: AtomicU32 = AtomicU32::new(0);

fn ms(ticks: u64) -> u64 {
    ticks * 1000 / timer::frequency() as u64
}

fn since_t0() -> u64 {
    ms(timer::now().wrapping_sub(T0.load(Relaxed)) as u64)
}

#[embassy_executor::task]
async fn heartbeat() {
    let mut w = Console::writer();
    let mut n: u32 = 0;
    loop {
        Timer::after(ticks_from_millis(1000)).await;
        n += 1;
        let _ = writeln!(w, "tick {n} t={}ms", since_t0());
    }
}

#[embassy_executor::task]
async fn hog() {
    let mut w = Console::writer();
    Timer::new(T0.load(Relaxed), ticks_from_millis(START_S * 1000)).await;
    let _ = writeln!(w, "hog {HOG_S}s empieza en t={}ms", since_t0());
    let target = HOG_S * timer::frequency() as u64;
    let mut last = Alarm::get_ticks().unwrap();
    let mut real: u64 = 0;
    while real < target {
        let raw = Alarm::get_ticks().unwrap();
        real += raw.wrapping_sub(last) as u64;
        last = raw;
    }
    let _ = writeln!(
        w,
        "hog {HOG_S}s termina: t={}ms, real={}ms",
        since_t0(),
        START_S as u64 * 1000 + ms(real)
    );
}

fn main() {
    T0.store(timer::now(), Relaxed);
    libtock::run(|spawner| {
        spawner.spawn(heartbeat().unwrap());
        spawner.spawn(hog().unwrap());
    })
}

/*
hog 510s empieza
hog 510s: real=510000ms now()=510000ms
*/

/*
hog 510s empieza en t=13000ms
hog 510s termina: t=11005ms, real=523000ms
*/