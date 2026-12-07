use advent_of_code_2026::solve;

fn check(day: u8, input: &str, part1: &str, part2: &str) {
    assert_eq!(solve(day, 1, input).unwrap(), part1);
    assert_eq!(solve(day, 2, input).unwrap(), part2);
}

#[test]
fn day01_frequency_extremes_and_crlf() {
    check(
        1,
        "2\r\n2\r\n2\r\n2\r\n3\r\n3\r\n3\r\n5\r\n5\r\n7\r\n11\r\n",
        "30",
        "385",
    );
}

#[test]
fn day02_revisits_require_a_full_lap_and_orders_can_change() {
    check(2, "orv\n", "11", "13");
    check(2, "rr", "12", "12");
}

#[test]
fn day03_counts_tilted_and_aligned_squares_once_each() {
    check(3, "##\n##\n", "1", "1");
    check(3, ".#.\n#.#\n.#.\n", "0", "1");
    check(3, "###\n###\n###\n", "5", "6");
    check(3, ".#..\n...#\n#...\n..#.\n", "0", "1");
}

#[test]
fn day04_period_does_not_have_to_divide_the_length() {
    check(4, "rgrgr\ngr\n", "4", "2");
    check(4, "???\n", "1", "1");
    check(4, "r?g\n", "3", "3");
}

#[test]
fn reports_unknown_parts_and_days() {
    for (day, part) in [(1, 3), (0, 1), (13, 1)] {
        assert!(solve(day, part, "").is_err());
    }
}

#[test]
fn day05_distinct_values_stop_at_the_correct_limits() {
    check(5, "[9]\n", "1107", "11106");
    check(5, "[*2] [oct] [bksp]", "0", "0");
    assert_eq!(solve(5, 1, "[2] [*2]").unwrap(), "344");
}

#[test]
fn day06_center_with_shuffled_labels_and_one_way_listings() {
    let mut input = String::new();
    let label = |i: usize| 900 + (7 * i) % 25;
    for i in (0..25).rev() {
        let mut next = Vec::new();
        if i % 5 != 4 {
            next.push(label(i + 1).to_string());
        }
        if i < 20 {
            next.push(label(i + 5).to_string());
        }
        if !next.is_empty() {
            input.push_str(&format!("{}-{}\n", label(i), next.join(",")));
        }
    }
    assert_eq!(solve(6, 1, &input).unwrap(), label(12).to_string());
    assert_eq!(solve(6, 1, "88-").unwrap(), "88");
    assert!(solve(6, 1, "7-8").is_err());
    assert!(solve(6, 2, &input).is_err());
}

#[test]
fn day06_orients_grid_in_absolute_coordinates() {
    let label = |x: usize, y: usize| match (x, y) {
        (27, 10) => 1,
        (9, 39) => 2,
        (36, 15) => 3,
        (2, 3) => 2026,
        _ => 3000 + x + 41 * y,
    };
    let mut input = String::new();
    for y in 0..41 {
        for x in 0..41 {
            if x < 40 {
                input.push_str(&format!("{}-{}\n", label(x, y), label(x + 1, y)));
            }
            if y < 40 {
                input.push_str(&format!("{}-{}\n", label(x, y), label(x, y + 1)));
            }
        }
    }
    assert_eq!(solve(6, 2, &input).unwrap(), "22,23");
}

#[test]
fn day07_follows_only_reachable_rules_and_preserves_exact_midpoints() {
    let input = "SHOVEL is between M and N\nN is +1,-1 from M\nM is between A and B\nA is at -2,10\nB is at 3,-7\nG is -4,+0 from H\n";
    assert_eq!(solve(7, 1, input).unwrap(), "1,1");
    assert!(solve(7, 1, "SHOVEL is +1,+0 from LOOP\nLOOP is +0,+0 from SHOVEL").is_err());
}
