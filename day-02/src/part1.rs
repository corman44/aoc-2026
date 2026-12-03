use nom::{Input, multi::count};
use std::collections::LinkedList;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {

    let program = input.trim().chars();
    let mut waypoints = "roygbv".chars().cycle();
    let _moved = waypoints.next();

    let mut count_total = 0;
    for color in program {
        while let Some(w) = waypoints.next() {
            if color == w {
                break;
            }
            count_total += 1;
        }
        count_total += 1
    }

    println!("Total Moves: {}", count_total);

    return Ok(count_total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn test_process() -> miette::Result<()> {
        // paste the example input from the puzzle description
        let input1 = "roygbv";
        let input2 = "vbgyor";
        let input3 = "vvvvvv";
        assert_eq!("11", process(input1)?);
        assert_eq!("30", process(input2)?);
        assert_eq!("35", process(input3)?);
        Ok(())
    }
}