//! Two small search experiments: binary game trees and 3x3 tile maps.
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn minimax(t: [i32; 4]) -> i32 {
    t[0].min(t[1]).max(t[2].min(t[3]))
}

fn alphabeta(t: [i32; 4], reverse: bool) -> (i32, usize) {
    let (mut best, mut reads) = (i32::MIN, 0);
    for branch in if reverse { [2, 0] } else { [0, 2] } {
        let mut worst = i32::MAX;
        for offset in if reverse { [1, 0] } else { [0, 1] } {
            worst = worst.min(t[branch + offset]);
            reads += 1;
            if worst <= best {
                break;
            }
        }
        best = best.max(worst);
    }
    (best, reads)
}

const ADJ: [&[usize]; 9] = [
    &[1,3], &[0,2,4], &[1,5], &[0,4,6], &[1,3,5,7],
    &[2,4,8], &[3,7], &[4,6,8], &[5,7],
];

fn astar(walls: usize) -> Option<usize> {
    let mut queue = BinaryHeap::from([Reverse((2, 0, 3))]);
    let mut best = [99; 9];
    best[3] = 0;
    while let Some(Reverse((_, g, node))) = queue.pop() {
        if g != best[node] {
            continue;
        }
        if node == 5 {
            return Some(g);
        }
        for &nbr in ADJ[node] {
            if walls & (1 << nbr) == 0 && g + 1 < best[nbr] {
                best[nbr] = g + 1;
                let h = 1usize.abs_diff(nbr / 3) + 2 - nbr % 3;
                queue.push(Reverse((g + 1 + h, g + 1, nbr)));
            }
        }
    }
    None
}

fn oracle(walls: usize) -> Option<usize> {
    let mut reached = 1 << 3;
    for steps in 0..9 {
        if reached & (1 << 5) != 0 {
            return Some(steps);
        }
        let prev = reached;
        for i in 0usize..9 {
            for j in 0usize..9 {
                if prev & (1 << i) != 0 && walls & (1 << j) == 0
                    && (i % 3).abs_diff(j % 3) + (i / 3).abs_diff(j / 3) == 1
                {
                    reached |= 1 << j;
                }
            }
        }
    }
    None
}

#[cfg_attr(test, test)]
fn checks() {
    for n in 0..81 {
        let t = [n % 3, n / 3 % 3, n / 9 % 3, n / 27];
        for reverse in [false, true] {
            let (value, reads) = alphabeta(t, reverse);
            assert_eq!(value, minimax(t));
            assert!((3..=4).contains(&reads));
        }
    }
    assert_eq!(alphabeta([8, 7, 1, 9], false), (7, 3));
    assert_eq!(alphabeta([8, 7, 1, 9], true), (7, 4));
    for mask in 0..128 {
        let walls = (mask & 7) | ((mask & 8) << 1) | ((mask & 112) << 2);
        assert_eq!(astar(walls), oracle(walls));
    }
    assert_eq!(astar(0), Some(2));
    assert_eq!(astar(16), Some(4));
    assert_eq!(astar(146), None);
    println!("162 tree-order checks; 128 wall-map checks");
}

fn main() {
    if std::env::args().any(|arg| arg == "--test") {
        checks();
        return;
    }
    let t = [8, 7, 1, 9];
    println!("Minimax={}; leaf reads: forward={}, reverse={}",
             minimax(t), alphabeta(t, false).1, alphabeta(t, true).1);
    println!("Relaxed distance=2; center wall: exact={}; full column: unreachable={}",
             astar(16).unwrap(), astar(146).is_none());
}
