# Day 8

https://adventofcode.com/2026/day/8

| part | answer | notes |
| ---- | ------ | ----- |
| 1    |        | build the string directly, 1334 letters |
| 2    |        | resolve single positions ~10^14 letters in, 6 hops each |

## The step rule

On step `N` (counting from 1), take the `N` letters starting at the `N`th
letter, and append them reversed:

    step 3 of "abcdeacb":   abcdeacb
                              ^^^   vvv
                            abcdeacbedc

Each step appends exactly `N` letters, so after step `N` the length is

    L_N = L0 + N(N+1)/2

The password is a window of the result, given as a 1-indexed start and a
length. Part 1's start is small; part 2 adds 10^14 to it.

## A seed of two letters is enough, forever

Step `N` reads the window `[N-1, 2N-2]` of the string *as it stands before the
step*, so that window has to exist already. Before step `N` the length is
`L0 + N(N-1)/2`, so the requirement is

    L0 + N(N-1)/2 >= 2N-1      i.e.      L0 >= 2N-1 - N(N-1)/2

The right-hand side peaks at **2**, at both `N=2` and `N=3`, and goes negative
from `N=5` on:

    N           1    2    3    4    5    6
    2N-1-T      1    2    2    1   -1   -4

So any seed of 2+ letters is safe for every step, and only a 1-letter seed
breaks the rule. This is asserted rather than assumed, because the failure is
silent in the worst way -- see below.

## Part 2: don't build the string

Part 2 moves the start to ~10^14. The string would be about 100 TB, so it
cannot be built. It does not need to be: every letter past the seed is a *copy*
of an earlier letter, so a single position can be traced back to the seed.

Two facts. Step `n` appends `n` letters, so blocks begin at triangular numbers
`T(k) = k(k+1)/2`, and block `n` covers offsets `[T(n-1), T(n))` past the seed:

    seed      [0, 5)   abcde
    step 1    [ 5, 6)  a            = reverse of s[0..0]  = reverse(a)
    step 2    [ 6, 8)  cb           = reverse of s[1..2]  = reverse(bc)
    step 3    [ 8,11)  edc          = reverse of s[2..4]  = reverse(cde)
    step 4    [11,15)  caed         = reverse of s[3..6]  = reverse(deac)
    step 5    [15,20)  ebcae        = reverse of s[4..8]  = reverse(eacbe)
    step 6    [20,26)  cdebca       = reverse of s[5..10] = reverse(acbedc)

And since the block is the reverse of `s[n-1 ..= 2n-2]`, offset `o` within it
is a copy of position `2n-2-o`.

One hop: subtract the seed length to get the offset `q`, find `q`'s block `n`,
take the offset within that block, jump to `2n-2-off`. Traced on a string small
enough to check by eye -- position 70, where the built string says `c`:

         p        q = p-5     step n     off     next p = 2n-2-off
        70            65         11       10     22-2-10 = 10
        10             5          3        2      6-2-2  =  2
      -> seed index 2 = 'c'

## Each hop is a square root

The jump target is at most `2n-2`, while the position jumped from is at least
`T(n-1) ~ n^2/2`. So a hop shrinks the position roughly by a square root, and
10^14 collapses in a handful of steps. The real trace for the part 2 example's
first letter, position `10^14 + 59`:

              p                   q            step n        off        next p
    100,000,000,000,059  100,000,000,000,054  14,142,136  1,749,874  26,534,396
         26,534,396           26,534,391           7,285      2,421      12,147
             12,147               12,142             156         52         258
                258                  253              23          0          44
                 44                   39               9          3          13
                 13                    8               4          2           4
    -> seed index 4 = 'e'

Six hops. 10^14 -> 10^7 -> 10^4 -> 10^2 -> ... The password sits in step
14,142,136 of a string that would be 100,000,012,392,324 letters long, and
part 2 runs faster than part 1 because it never allocates.

## Finding the block, and the float question

Inverting `T(n-1) <= q < T(n)` gives `n = floor((1 + sqrt(1 + 8q)) / 2)`:

    q      = 100,000,000,000,054
    1 + 8q = 800,000,000,000,433
    isqrt  =          28,284,271
    n      = (1 + 28,284,271)/2 = 14,142,136
    block spans [T(14142135), T(14142136))
              = [99,999,998,250,180, 100,000,012,392,316)   contains q

Two correction loops then walk `n` down or up until the bracket actually holds,
so the result is checked rather than trusted.

`u64::isqrt` is used rather than `f64::sqrt`, but **not** because a float would
be wrong here -- an earlier version of this note claimed that, and it is false.
Measured over triangular boundaries, which is where an off-by-one would hide:

    scale of q     boundaries tested    float wrong
    10^12                   8000                  0
    10^14                   8000                  0
    10^15                   8000                  0
    10^16                   8000               4000
    10^18                   8000               4000

An `f64` holds every integer exactly below `2^53 ~ 9.0e15`, and `1 + 8q` here
is only ~`8e14`. Float is fine at this puzzle's scale; it first fails past
`q ~ 1.1e15` where `1 + 8q` crosses `2^53`, and from 10^16 up *every* boundary
comes out one too high. The real reason for `isqrt` is that it is exact at
every scale and costs nothing, so no precision argument is needed at all.

## The trap: a 1-letter seed stalls rather than failing

`extend` reports a short seed as a window overflow. The resolver fails
differently and much worse: with `L0 = 1`, position 2 maps to **itself**, because
step 2's block is the reverse of `s[1..=2]`, which contains position 2. A
resolver without a guard spins forever instead of returning anything. Hence
`letter_at` carries its own `L0 >= 2` assertion with its own message, and a
`#[should_panic]` test pinning it. For 2+ letters every hop strictly decreases,
which is what proves termination -- `debug_assert!(next < p)` checks it on
every hop.

## Two readers, one answer

`password` builds the string; `password_resolved` never does. For any start
small enough to build, they must agree -- checked across 2 seeds x 11 starts x
3 lengths. That agreement is what licenses trusting the resolver alone at
10^14, where nothing can check it directly. Alongside it:

- all three derivations (simulator, inverting resolver, scanning resolver that
  shares no arithmetic with `step_containing`) agree on every position across
  five seeds
- `step_containing` brackets every offset below 5000, and the first *and* last
  offset of sampled blocks out to `n = 20,000,000`
- the alphabet never grows past the seed's letters, checked at 10^14 too
- five parse-rejection tests, each pinning its message
