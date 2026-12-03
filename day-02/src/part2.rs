#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let program = input.trim().chars();
    let mut waypoints = "roygbv".chars().cycle();
    let _moved = waypoints.next();

    // TODO collect each of the 

    Ok(("NOTDONE".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn test_process() -> miette::Result<()> {
        // paste the example input from the puzzle description
        let input = "";
        assert_eq!("", process(input)?);
        Ok(())
    }
}
