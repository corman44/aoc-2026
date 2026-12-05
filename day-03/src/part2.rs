use std::cmp::min_by;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let _ = input;

    // build 2d Vec of the map (using bool)
    let forest: Vec<Vec<bool>> = input.lines().map(|l| {
        l.chars()
            .map(|t| {
                t == '#'
            })
            .collect()
        })
        .collect();

    // println!("{:?}", forest);

    let max_h = forest.len();
    let max_w = forest.first().unwrap().len();

    // max square is the smaller of the 2 sizes
    let max_square = max_h.min(max_w);

    let mut sqr_count = 0;

    // loop through each square size
    for sqr in (1..max_square).into_iter() {
        // loop through each possible location for square and check if valid
        let mut h_idx = 0;
        let mut w_idx = 0;
        loop {

            // determine if sqr is out of bounds
            if w_idx + sqr >= max_w {
                // move down a row and start the column over
                h_idx += 1;
                w_idx = 0;
                continue;
            }
            if h_idx + sqr >= max_h {
                // out of row bounds and done with this sqr
                break;
            }

            // check if sqr exists at current idx's
            if forest[h_idx][w_idx] && forest[h_idx+sqr][w_idx] && forest[h_idx][w_idx+sqr] && forest[h_idx+sqr][w_idx+sqr] {
                sqr_count += 1;
            }

            // since we start at the top and work to the right, can always check downward diag square
            // loop through potential sizes of diag

            w_idx += 1;
        }

    }


    Ok(sqr_count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn test_process() -> miette::Result<()> {
        // paste the example input from the puzzle description
        let input1 = "#...#
.....
.....
.....
#...#";
        let input2 = ".#...
....#
.....
#....
...#.";
        let input3 = "..#..
.....
#...#
.....
..#..";
        let input4 = "....#..
.......
#......
.......
......#
.......
..#....";
        let input5 = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let input6 = "#.###
.##.#
##.##
.#.#.
.##.#";
        let input9 = "#####
#####
#####
#####
#####";
        assert_eq!("1", process(input1)?);
        assert_eq!("1", process(input2)?);
        assert_eq!("1", process(input3)?);
        assert_eq!("1", process(input4)?);
        assert_eq!("6", process(input5)?);
        assert_eq!("5", process(input6)?);
        assert_eq!("196", process(input9)?);
        Ok(())
    }
}
