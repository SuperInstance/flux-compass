# flux-compass

Headings in degrees on a circle, a spring-damper that turns a heading
toward a target, and — in sibling modules — goals, decision trees,
resource adaptation, and progress tracking for a FLUX agent. The compass
core is geometry; the modules around it are bookkeeping. This README
states both, because earlier documentation described only the compass
and left half the crate undiscoverable.

```toml
[dependencies]
flux-compass = "0.1.1"
```

## Why it exists

Which way is the agent facing, which way should it turn, and has it
arrived? Headings wrap, so naive subtraction fails at the 0°/360° seam;
this crate owns that arithmetic once. The negative space: no pathfinding,
no map, no sensor fusion, no geodesy — coordinates are flat `f64` pairs
in screen convention (below). For search over a grid use a pathfinding
crate; for tile retrieval by meaning use
[plato-tile-search](https://github.com/SuperInstance/plato-tile-search).
Earlier documentation listed ecosystem consumers (flux-navigate,
flux-simulator, flux-memory, …) that are not verified dependencies;
those claims are removed.

## Theory

**Convention.** Heading 0° is north, 90° east, increasing clockwise.
`forward(h) = (sin h, −cos h)`: north is $(0,-1)$, i.e. **y grows
southward** (screen coordinates). Every bearing in the crate follows
this convention; mixing it with mathematical convention (y northward,
angle from +x axis) mirrors every result.

- `diff(from, to)` is the signed shortest turn in $\[-180, 180]$:
  `diff(350, 10) = 20`, `diff(10, 350) = -20`. Exactly opposite headings
  return $+180$ or $-180$ depending on direction — the sign at the
  antipode is a convention, not information.
- `direction()` quantises to 8 sectors of 45° centred on the cardinals:
  N is $\[337.5°, 22.5°)$, NE $\[22.5°, 67.5°)$, and so on.
- `angle_between(a, b)` is the bearing from `a` to `b`,
  $\operatorname{atan2}(\Delta x, -\Delta y)$ normalised to $\[0,360)$.
  From $(0,0)$ to $(3,4)$ — east 3, *south* 4 in this convention — the
  bearing is $143.13°$ (south-east quadrant), **not** 90°. An earlier
  README example claimed 90°; it was wrong and is corrected here.
  `angle_between(p, p)` returns 0 by `atan2(0,0)=0`, a convention.
- `distance` is Euclidean.

**Turning.** `Compass::tick(dt)` integrates a spring-damper on the
angular error $\delta = $ `diff(heading, target)`:
$\ddot\theta = 4\delta - 3\dot\theta$, semi-implicit Euler, angular
velocity clamped to `turn_rate` (default 90°/s). Damping ratio
$\zeta = 3/(2\sqrt4) = 0.75$: underdamped, so a large turn overshoots
slightly before settling. `tick` returns `true` when
$|\delta| < 0.01°$ and $|\dot\theta| < 0.01°/s$, snapping heading to
target. Stability requires small `dt`: at `dt = 0.016` it settles in
about a second of simulated time; `dt ≥ 1` can oscillate or diverge —
the clamp bounds velocity, not error.

**Modules.** `goal` (goal trees with sub-goals, priorities, a
`PriorityScheduler`, equal/phase decomposition), `decision`
(condition/action trees over a `HashMap<String,String>` context),
`adaptation` (`Resources` accounting, outcome history, priority/resource
adjustment suggestions, a resource-aware planner), `progress`
(`ProgressTracker` with completion estimates from elapsed time). These
are heuristic bookkeeping: priorities and adjustments are arithmetic on
caller-supplied numbers, with no optimality guarantee.

## Worked example

```rust
use flux_compass::{angle_between, diff, distance, Compass, Direction, Vec2};

assert_eq!(diff(350.0, 10.0), 20.0);
assert_eq!(diff(10.0, 350.0), -20.0);
let origin = Vec2 { x: 0.0, y: 0.0 };
let target = Vec2 { x: 3.0, y: 4.0 }; // east 3, south 4 (y grows south)
assert_eq!(distance(origin, target), 5.0);
assert!((angle_between(origin, target) - 143.13010235415598).abs() < 1e-9);

let mut compass = Compass::new(0.0);
compass.set_target(90.0);
let mut ticks = 0;
while !compass.tick(0.016) && ticks < 10_000 { ticks += 1; }
assert_eq!(compass.heading, 90.0);
assert_eq!(compass.direction(), Direction::E);
assert_eq!(compass.offset(10.0).x, 10.0); // 10 units east
```

## API guide

| Item | Signature | Failure mode |
|---|---|---|
| `Compass::new(deg)`, `set_heading`, `set_target` | normalised to $\[0,360)$ | NaN heading propagates |
| `tick(dt) -> bool` | spring-damper step, `true` when settled | large `dt` unstable, see Theory |
| `direction() -> Direction`, `facing(target, tol) -> bool`, `offset(dist) -> Vec2` | readings | — |
| `diff`, `forward`, `distance`, `angle_between` | free functions | `angle_between(p,p) = 0` by convention |
| `goal::{Goal, GoalDecomposer, PriorityScheduler}` | goal trees + scheduling | scheduler is priority order, not optimal packing |
| `decision::{Condition, Action, DecisionTree}` | `decide(&ctx) -> Vec<Action>` | missing context keys make conditions false |
| `adaptation::{Resources, AdaptationEngine, ResourceAwarePlanner}` | accounting + suggestions | suggestions are heuristics |
| `progress::ProgressTracker` | `track/update_progress/estimate_completion` | estimate `None` without progress history |

Compass fields (`heading`, `target_heading`, `angular_velocity`,
`turn_rate`, `pos`) are public; writing them directly bypasses
normalisation — `tick` re-normalises heading each step, but a NaN
written into `heading` never recovers.

## Honest limitations

- Flat plane, screen-y convention; no latitude/longitude, no magnetic
  declination, no wrap-aware interpolation of positions.
- The spring constants (4, 3) are fixed; only `turn_rate` is tunable,
  via the public field.
- Goal/decision/adaptation/progress modules share no types with the
  compass core beyond living in the same crate; treat them as separate
  small libraries.
- No persistence, no clock: goal timestamps use a `now_ms()` helper
  reading system time, progress estimates depend on it.

## Not this? Look next

- Need energy budgeting for the agent being steered? Use
  [flux-energy](https://github.com/SuperInstance/flux-energy).
- Need trust gating before acting on a heading/goal? Use
  [flux-trust](https://github.com/SuperInstance/flux-trust).
- Need constraint checking of a planned action (forbidden patterns,
  dependencies)? Use
  [plato-constraints](https://github.com/SuperInstance/plato-constraints)
  or [plato-deadband](https://github.com/SuperInstance/plato-deadband).

## Goes with

Recipe: `angle_between(pos, goal_pos)` → `compass.set_target(bearing)` →
`tick(dt)` per frame until `true` → advance `pos` by `offset(speed*dt)`.
`goal::PriorityScheduler::next()` picks which goal's bearing to chase;
`progress::ProgressTracker` records arrival. Handoff types: `f64`
degrees, `Vec2 { x, y }` in screen convention.

## Help improve / expand

- Make spring constants fields with the current values as defaults;
  done when a test shows $\zeta \ge 1$ settings settle without overshoot
  and default behaviour is unchanged.
- `try_tick` refusing non-finite or oversized `dt`; additive only.
- A heading pair where `diff` is not the shortest turn falsifies the
  Theory section — submit the pair.

## References

- Craig, J. J. (2005). *Introduction to Robotics*, 3rd ed., ch. 2.
  (Rotation conventions; note this crate's y-south choice differs.)
- Ogata, K. (2010). *Modern Control Engineering*, 5th ed., ch. 5.
  (Second-order response, damping ratio $\zeta$.)

MIT. Zero dependencies.
