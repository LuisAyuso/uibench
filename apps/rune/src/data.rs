//! The seeded host generator and the worker thread that feeds the UI.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::Duration;

use rune::AppHandle;

use crate::State;

pub const HOST_COUNT: usize = 10_000;
pub const HISTORY: usize = 30;
pub const REGIONS: [&str; 5] = ["eu-west", "eu-central", "us-east", "us-west", "ap-south"];

const BATCH: usize = 500;
const TICK: Duration = Duration::from_millis(100);

struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

pub struct Host {
    pub name: String,
    pub region: &'static str,
    pub cpu: u32,
    pub online: bool,
    pub history: VecDeque<u32>,
}

impl Host {
    fn generate(i: usize, rng: &mut Rng) -> Host {
        let region = REGIONS[rng.next() as usize % REGIONS.len()];
        let cpu = rng.next() % 101;
        let online = !rng.next().is_multiple_of(10);
        Host { name: format!("host-{i}"), region, cpu, online, history: VecDeque::from([cpu; HISTORY]) }
    }

    fn set_cpu(&mut self, cpu: u32) {
        self.cpu = cpu;
        self.history.pop_front();
        self.history.push_back(cpu);
    }

    pub fn alert(&self) -> bool {
        self.online && self.cpu > 90
    }
}

pub fn run(app: &AppHandle<State>, paused: &AtomicBool) {
    let mut rng = Rng(0x2545_F491);
    for first in (0..HOST_COUNT).step_by(BATCH) {
        sleep(TICK);
        let batch: Vec<Host> = (first..first + BATCH).map(|i| Host::generate(i, &mut rng)).collect();
        app.update(move |s, _| s.hosts.extend(batch));
    }
    loop {
        sleep(TICK);
        if paused.load(Ordering::Relaxed) {
            continue;
        }
        let changes: Vec<(usize, u32)> =
            (0..200).map(|_| (rng.next() as usize % HOST_COUNT, rng.next() % 101)).collect();
        app.update(move |s, tx| {
            tx.animated();
            for (i, cpu) in changes {
                s.hosts[i].set_cpu(cpu);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_history_keeps_the_last_values() {
        let mut host = Host::generate(0, &mut Rng(0x2545_F491));
        host.set_cpu(7);
        host.set_cpu(8);
        assert_eq!(host.history.len(), HISTORY);
        assert_eq!(host.history.iter().rev().take(2).copied().collect::<Vec<_>>(), [8, 7]);
    }
}
