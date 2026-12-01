#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let _ = input;
    todo!("{{project-name}} - part 1")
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
