//! Independent TAOCP Volumes 1 and 3 teaching labs.
fn gcd_trace(mut a: u32, mut b: u32) -> (u32, Vec<(u32, u32)>) {
    let mut steps = Vec::new();
    while b != 0 {
        (a, b) = (b, a % b);
        steps.push((a, b));
    }
    (a, steps)
}

type Node = (i32, Option<usize>, Option<usize>);

fn inorder(nodes: &[Node], mut index: Option<usize>) -> Vec<i32> {
    let (mut stack, mut out) = (Vec::new(), Vec::new());
    loop {
        while let Some(i) = index {
            stack.push(i);
            index = nodes[i].1;
        }
        let Some(i) = stack.pop() else { break };
        out.push(nodes[i].0);
        index = nodes[i].2;
    }
    out
}

fn inv_count(xs: &[i32]) -> (Vec<i32>, usize) {
    if xs.len() < 2 {
        return (xs.to_vec(), 0);
    }
    let mid = xs.len() / 2;
    let (left, a) = inv_count(&xs[..mid]);
    let (right, b) = inv_count(&xs[mid..]);
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::with_capacity(xs.len());
    let mut count = a + b;
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            out.push(left[i]);
            i += 1;
        } else {
            out.push(right[j]);
            j += 1;
            count += left.len() - i;
        }
    }
    out.extend(&left[i..]);
    out.extend(&right[j..]);
    (out, count)
}

fn stable_merge(left: &[(i32, char)], right: &[(i32, char)]) -> Vec<(i32, char)> {
    let mut out = Vec::with_capacity(left.len() + right.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if left[i].0 <= right[j].0 {
            out.push(left[i]);
            i += 1;
        } else {
            out.push(right[j]);
            j += 1;
        }
    }
    out.extend_from_slice(&left[i..]);
    out.extend_from_slice(&right[j..]);
    out
}

fn lower_bound(xs: &[i32], key: i32) -> usize {
    let (mut lo, mut hi) = (0, xs.len());
    while lo < hi {
        let m = lo + (hi - lo) / 2;
        if xs[m] < key {
            lo = m + 1;
        } else {
            hi = m;
        }
    }
    lo
}

fn intersection(left: &[i32], right: &[i32]) -> Vec<i32> {
    use std::cmp::Ordering;
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < left.len() && j < right.len() {
        match left[i].cmp(&right[j]) {
            Ordering::Less => i += 1,
            Ordering::Greater => j += 1,
            Ordering::Equal => {
                out.push(left[i]);
                i += 1;
                j += 1;
            }
        }
    }
    out
}

fn joined(xs: impl IntoIterator<Item = impl ToString>) -> String {
    xs.into_iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn demo(chapter: u32) -> String {
    match chapter {
        1 => {
            let (gcd, steps) = gcd_trace(84, 30);
            format!(
                "gcd={gcd}; remainders={}",
                joined(steps.into_iter().map(|(_, b)| b))
            )
        }
        2 => format!(
            "inorder={}",
            joined(inorder(
                &[
                    (4, Some(1), Some(4)),
                    (2, Some(2), Some(3)),
                    (1, None, None),
                    (3, None, None),
                    (6, None, None)
                ],
                Some(0)
            ))
        ),
        5 => {
            let (_, n) = inv_count(&[4, 1, 3, 2]);
            format!(
                "inversions={n}; stable tags={}",
                joined(
                    stable_merge(&[(1, 'A'), (3, 'B')], &[(1, 'C'), (2, 'D')])
                        .into_iter()
                        .map(|(_, t)| t)
                )
            )
        }
        6 => format!(
            "bounds={}; intersection={}",
            joined([4, 6].map(|k| lower_bound(&[2, 4, 4, 9], k))),
            joined(intersection(&[2, 5, 9, 13], &[1, 5, 10, 13]))
        ),
        _ => panic!("chapter must be 1, 2, 5 or 6"),
    }
}

fn main() {
    let a: Vec<u32> = std::env::args()
        .skip(1)
        .map(|x| x.parse().unwrap())
        .collect();
    for n in if a.is_empty() { vec![1, 2, 5, 6] } else { a } {
        println!("{n:02} {}", demo(n));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divisibility_oracle() {
        for a in 0..30 {
            for b in 0..30 {
                let (gcd, _) = gcd_trace(a, b);
                assert_eq!(
                    gcd,
                    (1..=a.max(b))
                        .rev()
                        .find(|&k| a % k == 0 && b % k == 0)
                        .unwrap_or(0)
                );
            }
        }
    }

    #[test]
    fn asymmetric_tree() {
        let nodes = [(2, None, Some(1)), (5, Some(2), None), (4, None, None)];
        assert_eq!(inorder(&nodes, Some(0)), [2, 4, 5]);
        assert!(inorder(&nodes, None).is_empty());
    }

    #[test]
    fn inversion_pairs_and_stability() {
        for encoding in 0..243 {
            let values: Vec<i32> = (0..5).map(|i| encoding / 3_i32.pow(i) % 3).collect();
            let pairs = (0..5)
                .map(|i| (i + 1..5).filter(|&j| values[i] > values[j]).count())
                .sum();
            let mut sorted = values.clone();
            sorted.sort_unstable();
            assert_eq!(inv_count(&values), (sorted, pairs));
        }
        assert_eq!(
            stable_merge(&[(1, 'A'), (1, 'B')], &[(1, 'C')]),
            [(1, 'A'), (1, 'B'), (1, 'C')]
        );
    }

    #[test]
    fn compare_indices_to_scan() {
        for xs in [&[][..], &[2, 4, 4, 9], &[0, 0, 0]] {
            for key in -1..11 {
                assert_eq!(
                    lower_bound(xs, key),
                    xs.iter().position(|&v| v >= key).unwrap_or(xs.len())
                );
            }
        }
        assert_eq!(intersection(&[2, 5, 7, 9], &[5, 6, 9]), [5, 9]);
        assert!(intersection(&[], &[0, 2]).is_empty());
    }
}
