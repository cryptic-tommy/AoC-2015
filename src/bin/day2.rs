fn main () {
    aoc_2015::solve(part1, part2);
}

fn read_data() -> Vec<String> {
    let input: Vec<String> = include_str!("../../inputs/day2.txt").trim().split("\n").map(|x| x.to_string()).collect();
    return input;
}

// 2*l*w + 2*w*h + 2*h*l

fn part1() {
    let contents: Vec<String> = read_data();
    let mut total_area: i32 = 0;
    for content in contents {
        total_area += calculate_area(&content);
    }
    println!("Total area: {}", total_area);
}

fn calculate_area(dimensions: &String) -> i32 {
    let dimensions: Vec<i32> = dimensions.split("x").map(|x| x.parse::<i32>().unwrap()).collect();
    let lw_area: i32 = dimensions[0]*dimensions[1];
    let wh_area: i32 = dimensions[1]*dimensions[2];
    let hl_area: i32 = dimensions[0]*dimensions[2];
    let surfaces: [i32; 3] = [lw_area, wh_area, hl_area];
    let box_area: i32 = 2*lw_area + 2*wh_area + 2*hl_area;
    return box_area + surfaces.iter().min().unwrap();
}

fn part2() {
    let contents: Vec<String> = read_data();
    let mut total_ribbon: i32 = 0;
    for content in contents {
        let dimensions: Vec<i32> = content.split("x").map(|x| x.parse::<i32>().unwrap()).collect();
        total_ribbon += calculate_ribbon_length(dimensions);
    }
    println!("Total ribbon length: {}", total_ribbon);
}

fn calculate_ribbon_length(dimensions: Vec<i32>) -> i32 {
    let two_smallest: Vec<i32> = {
        let mut dims = dimensions.clone();
        dims.sort();
        dims[0..2].to_vec()
    };

    let ribbon_length: i32 = 2*two_smallest[0] + 2*two_smallest[1] + dimensions.iter().product::<i32>();

    return ribbon_length;
}