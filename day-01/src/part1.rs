use std::collections::HashMap;


#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {

    let mut collect: Vec<i32> = input.lines().map(|x| {
        x.parse::<i32>()
        .expect(&format!("Unable to pars: {}", x).to_string())
    })
    .collect();

    collect.sort_by(|a,b| b.cmp(a));

    let mut counts: HashMap<i32, i32> = HashMap::new();

    for id in collect.iter() {
        if !counts.contains_key(id) {
            counts.insert(*id, 1);
        }
        else {
            counts.insert(*id, counts[id] + 1);
        }
    }

    let mut v_count: Vec<_> = counts.iter().collect();
    v_count.sort_by(|a,b| b.1.cmp(a.1));

    return Ok((v_count[0].0 * v_count[1].0 * v_count[2].0).to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn test_process() -> miette::Result<()> {
        // paste the example input from the puzzle description
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

        assert_eq!("186276", process(input)?);
        Ok(())
    }
}
