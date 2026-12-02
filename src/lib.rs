use std::time::Instant;

pub fn solve(part1: impl FnOnce(), part2: impl FnOnce()) {
    let t1 = Instant::now();
    part1();
    println!("Part 1 took: {:?}\n", t1.elapsed());

    let t2 = Instant::now();
    part2();
    println!("Part 2 took: {:?}", t2.elapsed());
}