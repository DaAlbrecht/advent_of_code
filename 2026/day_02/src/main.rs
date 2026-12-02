fn main() {
    let input = std::fs::read_to_string("input").unwrap();

    dbg!(part_01(&input));
    dbg!(part_02(&input));
}

fn part_01(input: &str) -> usize {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut prev = 0;
    let mut total = 0;

    for c in input.chars() {
        if let Some(next) = colors.iter().position(|&color| color == c) {
            let steps = (next + 6 - prev) % 6;
            total += if steps == 0 { 6 } else { steps };
            prev = next;
        }
    }

    total
}

fn part_02(input: &str) -> usize {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut counts = [0; 6];

    for c in input.chars() {
        if let Some(i) = colors.iter().position(|&color| color == c) {
            counts[i] += 1;
        }
    }

    let mut prev = 0;
    let mut total = 0;

    while counts.iter().any(|&n| n > 0) {
        for steps in (1..=6).rev() {
            let next = (prev + steps) % 6;

            if counts[next] > 0 {
                counts[next] -= 1;
                total += steps;
                prev = next;
                break;
            }
        }
    }

    total
}

#[cfg(test)]
mod tests {
    use crate::{part_01, part_02};

    #[test]
    fn test_01() {
        assert_eq!(part_01("roygbv"), 11);
        assert_eq!(part_01("vbgyor"), 30);
        assert_eq!(part_01("vvvvvv"), 35);
    }

    #[test]
    fn test_02() {
        assert_eq!(part_02("vrvbvg"), 33);
        assert_eq!(part_02("groovyyoyo"), 55);
        assert_eq!(part_02("roygbvroygbvroygbv"), 103);
    }
}
