use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("input").unwrap();

    dbg!(part_01(&input));
    dbg!(part_02(&input));
}

fn frequencies(input: &str) -> HashMap<usize, usize> {
    let mut devices = HashMap::new();

    for line in input.lines() {
        *devices.entry(line.parse::<usize>().unwrap()).or_default() += 1;
    }

    devices
}

fn solve(input: &str, most_common: bool) -> usize {
    let mut devices: Vec<_> = frequencies(input).into_iter().collect();

    devices.sort_unstable_by(|a, b| {
        if most_common {
            b.1.cmp(&a.1)
        } else {
            a.1.cmp(&b.1)
        }
    });

    devices.iter().take(3).map(|&(id, _)| id).product()
}

fn part_01(input: &str) -> usize {
    solve(input, true)
}

fn part_02(input: &str) -> usize {
    solve(input, false)
}

#[cfg(test)]
mod tests {
    use crate::{part_01, part_02};

    const INPUT: &str = "57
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

    #[test]
    fn test_01() {
        assert_eq!(part_01(INPUT), 186_276);
    }

    #[test]
    fn test_02() {
        assert_eq!(part_02(INPUT), 193_050);
    }
}
