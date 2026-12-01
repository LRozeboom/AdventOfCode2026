use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::collections::HashMap;

fn main() {
    if let Ok(lines) = read_lines("./input.txt") {

        let mut occurs = HashMap::new();

        for line in lines.map_while(Result::ok) {
            let value = line.parse::<i32>().unwrap();

            *occurs.entry(value).or_insert(0) += 1;
        }

        let mut result_min = 1;
        let mut result_max = 1;

        for _i in 0..3 {
            let val_to_remove_min = *occurs.iter().min_by(|a, b| a.1.cmp(&b.1)).unwrap().0;
            let val_to_remove_max = *occurs.iter().max_by(|a, b| a.1.cmp(&b.1)).unwrap().0;

            occurs.remove(&val_to_remove_min);
            occurs.remove(&val_to_remove_max);


            result_min *= val_to_remove_min;
            result_max *= val_to_remove_max;
        }

        println!("Result min: {:?}", result_min);
        println!("Result max {:?}", result_max);
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}