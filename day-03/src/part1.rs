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

            // TODO: handle special case for 1x1 square

            // TODO: Need to check all diags by checking to the right and down first, if match, then check other 2 spots
            for diag_off in (1..sqr-1).into_iter(){
                if forest[h_idx+diag_off][w_idx+sqr] {
                    // matched the other top part of square, now check bounds, then check if square
                    
                    // bound check
                    let l_off: i32 = (w_idx - diag_off).try_into().unwrap();
                    if l_off < 0  || 
                    (h_idx + diag_off) >= max_h {
                        break;
                    }
                }
            }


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
        let input2 = ".#..#
.....
.....
.#..#
.....";
        let input3 = ".....
.....
.##..
.##..
.....
";
        let input4 = "#.###
.##.#
##.##
.#.#.
.##.#";
        let input5 = "#..#
.##.
.##.
#..#";
        let input6 = "#...#
.....
..#.#
.....
#.#.#";
        let input7 = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let input8 = "#.#.#
.....
#.#.#
.....
#.#.#";
        let input9 = "#####
#####
#####
#####
#####";
        assert_eq!("1", process(input1)?);
        assert_eq!("1", process(input2)?);
        assert_eq!("1", process(input3)?);
        assert_eq!("1", process(input4)?);
        assert_eq!("2", process(input5)?);
        assert_eq!("2", process(input6)?);
        assert_eq!("2", process(input7)?);
        assert_eq!("5", process(input8)?);
        assert_eq!("30", process(input9)?);
        Ok(())
    }
}
