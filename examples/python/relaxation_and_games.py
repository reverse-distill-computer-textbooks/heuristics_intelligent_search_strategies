"""Two small search experiments: binary game trees and 3x3 tile maps."""

import heapq
import itertools
import sys

NEIGHBORS = tuple(tuple(j for j in range(9)
                        if abs(i // 3 - j // 3) + abs(i % 3 - j % 3) == 1)
                  for i in range(9))


def minimax(t):
    return max(min(t[:2]), min(t[2:]))


def alphabeta(t, reverse=False):
    # The root maximizes; its two children minimize. Count leaf reads.
    best, reads = float("-inf"), 0
    for branch in (2, 0) if reverse else (0, 2):
        worst = float("inf")
        for offset in (1, 0) if reverse else (0, 1):
            worst = min(worst, t[branch + offset])
            reads += 1
            if worst <= best:
                break
        best = max(best, worst)
    return best, reads


def astar(walls):
    # State 3 to state 5. Manhattan distance is the open-board optimum.
    queue, best = [(2, 0, 3)], [99] * 9
    best[3] = 0
    while queue:
        _, g, node = heapq.heappop(queue)
        if g != best[node]:
            continue
        if node == 5:
            return g
        for nbr in NEIGHBORS[node]:
            if not walls & (1 << nbr) and g + 1 < best[nbr]:
                best[nbr] = g + 1
                h = abs(1 - nbr // 3) + 2 - nbr % 3
                heapq.heappush(queue, (g + 1 + h, g + 1, nbr))
    return None


def oracle(walls):
    # Boolean, simultaneous reachability layers, independent of the heap.
    reached = {3}
    for steps in range(9):
        if 5 in reached:
            return steps
        reached |= {j for i in reached for j in range(9)
                    if not walls & (1 << j)
                    and (abs(i % 3 - j % 3), abs(i // 3 - j // 3)) in ((0, 1), (1, 0))}
    return None


def test():
    for t in itertools.product(range(3), repeat=4):
        for order in (False, True):
            value, reads = alphabeta(t, order)
            assert value == minimax(t) and 3 <= reads <= 4
    assert alphabeta((8, 7, 1, 9)) == (7, 3)
    assert alphabeta((8, 7, 1, 9), True) == (7, 4)
    for mask in range(128):
        walls = (mask & 7) | ((mask & 8) << 1) | ((mask & 112) << 2)
        assert astar(walls) == oracle(walls)
    assert astar(0) == 2 and astar(16) == 4 and astar(146) is None
    print("162 tree-order checks; 128 wall-map checks")


def demo():
    t = (8, 7, 1, 9)
    print(f"Minimax={minimax(t)}; leaf reads: forward={alphabeta(t)[1]}, reverse={alphabeta(t, True)[1]}")
    print(f"Relaxed distance=2; center wall: exact={astar(16)}; full column: unreachable={str(astar(146) is None).lower()}")


if __name__ == "__main__":
    test() if "--test" in sys.argv[1:] else demo()
