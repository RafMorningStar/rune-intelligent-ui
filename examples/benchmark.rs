use rune_parts::live::{Event, Limits, Node, Surface};
use std::{hint::black_box, time::Instant};

const ITERATIONS: usize = 2_000;
const SAMPLES: usize = 7;

fn measure(mut work: impl FnMut(usize)) -> (f64, f64, f64) {
    for index in 0..100 {
        work(index);
    }
    let mut trials: Vec<_> = (0..SAMPLES)
        .map(|_| {
            let start = Instant::now();
            for index in 0..ITERATIONS {
                work(index);
            }
            start.elapsed().as_secs_f64() * 1_000_000.0 / ITERATIONS as f64
        })
        .collect();
    trials.sort_by(f64::total_cmp);
    (trials[0], trials[SAMPLES / 2], trials[SAMPLES - 1])
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("pass the Phase I Poisson fixture path");
    let markdown = std::fs::read_to_string(path).unwrap();
    let source = markdown
        .split_once("```ui-live\n")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;
    let surface = Surface::parse(source, Limits::CHAT).unwrap();
    let Node::Section { children, .. } = surface.root() else {
        panic!("missing chart section")
    };
    let expression = children
        .iter()
        .find_map(|node| match node {
            Node::Bars { value, .. } => Some(value),
            _ => None,
        })
        .expect("missing chart values");

    let parse = measure(|_| {
        black_box(Surface::parse(black_box(source), Limits::CHAT).unwrap());
    });
    let mut state = surface.initial();
    let update = measure(|index| {
        let value = if index.is_multiple_of(2) { 7.0 } else { 8.0 };
        black_box(surface.dispatch(&mut state, "rate", None, Event::Slide(value)));
        let mut frame = surface.frame(&state);
        for index in 0..41 {
            black_box(frame.evaluate(expression, Some(index)));
        }
    });
    println!(
        "samples={SAMPLES} iterations={ITERATIONS} unit=us/operation statistic=min,median,max"
    );
    println!(
        "parse_and_validate={:.3},{:.3},{:.3}",
        parse.0, parse.1, parse.2
    );
    println!(
        "slider_and_41_values={:.3},{:.3},{:.3}",
        update.0, update.1, update.2
    );
}
