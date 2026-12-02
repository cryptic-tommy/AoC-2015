use std::fs;

fn main() {
    println!("PART 1");
    part1();
    println!("PART 2");
    part2();
}

fn read_data() -> String {
    let contents = fs::read_to_string("src/input.rs").expect("Should have been able to read the file");
    return contents;
}

fn part1() {
    let up = "(";
    let down = ")";
    let contents = read_data();
    let up_count: i32 = contents.matches(up).count().try_into().unwrap();
    let down_count: i32 = contents.matches(down).count().try_into().unwrap();
    
    let result: i32 = (up_count - down_count).try_into().unwrap();
    println!("{}", result);
}

fn part2() {
    let up: char = '(';
    let down: char = ')';
    let contents = read_data();
    let mut position: i32 = 0;
    let mut floor: i32 = 0;
    for i in contents.chars() {
        if i == up {
            floor += 1;
        }
        else if i == down {
            floor -= 1;
        }
        position += 1;
        if floor < 0 { 
            println!("Position: {}\nBye Bai", position);
            break;
        }
    }
}