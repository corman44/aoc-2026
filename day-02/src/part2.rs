use std::{collections::BTreeMap, iter::repeat};

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let program = input.trim().chars();
    let mut waypoints = "roygbv".chars().cycle();
    let _moved = waypoints.next();

    let mut color_dist: BTreeMap<char, i32> = BTreeMap::new();
    for color in program {
        color_dist.entry(color)
            .and_modify(|c| {
                *c += 1;
            })
            .or_insert(1);
    }
    println!("Map: {:?}",color_dist);

    let mut curr_color = 'r';
    let mut my_prog: Vec<char> = vec![];

    loop {

        if let Some(&num) = color_dist.get(&curr_color) {
            my_prog.append(&mut repeat(curr_color).take(num.try_into().unwrap()).collect());
        }

        curr_color = furthest_color(curr_color);


        if curr_color == 'r' {
            break;
        }
    }

    println!("my_prog: {:?}", my_prog);

    let mut count_total = 0;
    for color in my_prog {
        while let Some(w) = waypoints.next() {
            if color == w {
                break;
            }
            count_total += 1;
        }
        count_total += 1
    }

    Ok(count_total.to_string())
}

fn furthest_color(input: char) -> char {
    match input {
        'r' => return 'v',
        'o' => return 'r',
        'y' => return 'o',
        'g' => return 'y',
        'b' => return 'g',
        'v' => return 'b',
        _ => return 'r'
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn test_process() -> miette::Result<()> {
        // paste the example input from the puzzle description
        let input1 = "rybryb";
        let input2 = "vrvbvg";
        let input3 = "groovyyoyo";
        let input4 = "roygbvroygbvroygbv";
        assert_eq!("32", process(input1)?);
        assert_eq!("33", process(input2)?);
        assert_eq!("55", process(input3)?);
        assert_eq!("103", process(input4)?);
        Ok(())
    }
}
