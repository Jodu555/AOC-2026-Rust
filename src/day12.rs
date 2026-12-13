use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs::read_to_string;

pub fn run(silence: bool) {
    let input = read_to_string("input-day12.txt").unwrap();

    let res_part1 = part1(&input);
    if !silence {
        println!("Part 1: {}", res_part1);
    }

    //This Day does not have a part 2
}

pub const DIRS: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

#[derive(Clone)]
struct Grid {
    grid: Vec<u8>,
    width: i64,
    height: i64,
}

fn parse_grid(input: &str) -> Grid {
    let lines = input.lines().collect::<Vec<_>>();
    let height = lines.len() as i64;
    let width = lines[0].len() as i64;
    let grid = lines
        .into_iter()
        .flat_map(|l| l.bytes())
        .collect::<Vec<u8>>();

    Grid {
        grid,
        width,
        height,
    }
}

impl Grid {
    fn get(&self, x: i64, y: i64) -> u8 {
        self.grid[(y as usize) * self.width as usize + (x as usize)]
    }

    fn has(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Dir {
    Top,
    Bottom,
    Left,
    Right,
}

struct Exit {
    steps: u64,

    next_dir: Dir,

    next_pos: (i64, i64),
}

struct Room {
    name: u8,
    map: Grid,
    template: Grid,
    from_left: HashMap<(i64, i64), Vec<Exit>>,
    from_top: HashMap<(i64, i64), Vec<Exit>>,
    from_right: HashMap<(i64, i64), Vec<Exit>>,
    from_bottom: HashMap<(i64, i64), Vec<Exit>>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    steps: u64,
    map_pos: (i64, i64),
    pos: (i64, i64),
    dir: Dir,
}

fn find_exits_mundane_way(start: (i64, i64), grid: &Grid) -> Vec<Exit> {
    let mut queue = VecDeque::new();
    let mut seen = HashSet::new();

    queue.push_back((start, 0));
    seen.insert(start);

    let mut result = Vec::new();

    while let Some((pos, steps)) = queue.pop_front() {
        if steps > 1 {
            if pos.1 == -1 {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Top,
                    next_pos: pos,
                });
                continue;
            }
            if pos.1 == grid.height {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Bottom,
                    next_pos: pos,
                });
                continue;
            }
            if pos.0 == -1 {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Left,
                    next_pos: pos,
                });
                continue;
            }
            if pos.0 == grid.width {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Right,
                    next_pos: pos,
                });
                continue;
            }
        } else if !grid.has(pos.0, pos.1) {
            continue;
        }

        for (dx, dy) in DIRS {
            let new_x = pos.0 + dx;
            let new_y = pos.1 + dy;
            if (!grid.has(new_x, new_y) || grid.get(new_x, new_y) != b'#')
                && seen.insert((new_x, new_y))
            {
                queue.push_back(((new_x, new_y), steps + 1));
            }
        }
    }

    result
}

fn find_exits_recursive(
    start_map: (i64, i64),
    start: (i64, i64),
    dir: Dir,
    map: &Grid,
    rooms: &[Option<Room>],
    width: i64,
    height: i64,
) -> Vec<Exit> {
    let mut queue = BinaryHeap::new();
    queue.push(State {
        steps: 0,
        map_pos: start_map,
        pos: start,
        dir,
    });

    let mut best: HashMap<(i64, i64), u64> = HashMap::default();
    best.insert(start, 0);

    let mut result = Vec::new();

    while let Some(State {
        steps,
        map_pos,
        pos,
        dir,
    }) = queue.pop()
    {
        if steps > 0 {
            if map_pos.1 == -1 {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Top,
                    next_pos: pos,
                });
                continue;
            }
            if map_pos.1 == map.height {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Bottom,
                    next_pos: pos,
                });
                continue;
            }
            if map_pos.0 == -1 {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Left,
                    next_pos: pos,
                });
                continue;
            }
            if map_pos.0 == map.width {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Right,
                    next_pos: pos,
                });
                continue;
            }
        } else if !map.has(map_pos.0, map_pos.1) {
            continue;
        }

        let room = &rooms[map.get(map_pos.0, map_pos.1) as usize]
            .as_ref()
            .unwrap();
        let next = match dir {
            Dir::Right => &room.from_left,
            Dir::Left => &room.from_right,
            Dir::Bottom => &room.from_top,
            Dir::Top => &room.from_bottom,
        };
        if next.is_empty() {
            continue;
        }

        if let Some(next) = next.get(&(pos.0 % width, pos.1 % height)) {
            for n in next {
                let (dx, dy) = match n.next_dir {
                    Dir::Right => (1, 0),
                    Dir::Left => (-1, 0),
                    Dir::Bottom => (0, 1),
                    Dir::Top => (0, -1),
                };

                let new_x = map_pos.0 * width + n.next_pos.0;
                let new_y = map_pos.1 * height + n.next_pos.1;
                let new_steps = steps + n.steps;
                if *best.get(&(new_x, new_y)).unwrap_or(&u64::MAX) > new_steps {
                    best.insert((new_x, new_y), new_steps);

                    let mnx = map_pos.0 + dx;
                    let mny = map_pos.1 + dy;

                    queue.push(State {
                        steps: new_steps,
                        map_pos: (mnx, mny),
                        pos: (new_x, new_y),
                        dir: n.next_dir,
                    });
                }
            }
        }
    }

    result
}

fn expand(room: &Room, rooms: &[Option<Room>], width: i64, height: i64) -> Room {
    let mut from_left = HashMap::default();
    let mut from_top = HashMap::default();
    let mut from_right = HashMap::default();
    let mut from_bottom = HashMap::default();

    for x in 0..room.map.width {
        for start in &rooms[room.map.get(x, 0) as usize]
            .as_ref()
            .unwrap()
            .from_top
        {
            let start = (x * width + start.0.0, start.0.1);
            let exits =
                find_exits_recursive((x, 0), start, Dir::Bottom, &room.map, rooms, width, height);
            if !exits.is_empty() {
                from_top.insert(start, exits);
            }
        }

        for start in &rooms[room.map.get(x, room.map.height - 1) as usize]
            .as_ref()
            .unwrap()
            .from_bottom
        {
            let start = (
                x * width + start.0.0,
                (room.map.height - 1) * height + start.0.1,
            );
            let exits = find_exits_recursive(
                (x, room.map.height - 1),
                start,
                Dir::Top,
                &room.map,
                rooms,
                width,
                height,
            );
            if !exits.is_empty() {
                from_bottom.insert(start, exits);
            }
        }
    }

    for y in 0..room.map.height {
        for start in &rooms[room.map.get(0, y) as usize]
            .as_ref()
            .unwrap()
            .from_left
        {
            let start = (start.0.0, y * height + start.0.1);
            let exits =
                find_exits_recursive((0, y), start, Dir::Right, &room.map, rooms, width, height);
            if !exits.is_empty() {
                from_left.insert(start, exits);
            }
        }

        // from right
        for start in &rooms[room.map.get(room.map.width - 1, y) as usize]
            .as_ref()
            .unwrap()
            .from_right
        {
            let start = (
                (room.map.width - 1) * width + start.0.0,
                y * height + start.0.1,
            );
            let exits = find_exits_recursive(
                (room.map.width - 1, y),
                start,
                Dir::Left,
                &room.map,
                rooms,
                width,
                height,
            );
            if !exits.is_empty() {
                from_right.insert(start, exits);
            }
        }
    }

    Room {
        name: room.name,
        map: room.map.clone(),
        template: room.template.clone(),
        from_left,
        from_top,
        from_right,
        from_bottom,
    }
}

pub fn part1(input: &str) -> u64 {
    let input = input.replace("\r\n", "\n");

    let mut rooms: [Option<Room>; 256] = [const { None }; 256];
    for r in input.split("\n\n\n") {
        let mut blocks = r.split("\n\n");

        let name = blocks.next().unwrap().as_bytes()[6];
        let map = parse_grid(blocks.next().unwrap());
        let template = parse_grid(blocks.next().unwrap());

        let mut from_left = HashMap::default();
        let mut from_top = HashMap::default();
        let mut from_right = HashMap::default();
        let mut from_bottom = HashMap::default();

        for x in 0..template.width {
            if template.get(x, 0) == b'.' {
                let start = (x, 0);
                let exits = find_exits_mundane_way(start, &template);
                if !exits.is_empty() {
                    from_top.insert(start, exits);
                }
            }

            if template.get(x, template.height - 1) == b'.' {
                let start = (x, template.height - 1);
                let exits = find_exits_mundane_way(start, &template);
                if !exits.is_empty() {
                    from_bottom.insert(start, exits);
                }
            }
        }

        for y in 0..template.height {
            if template.get(0, y) == b'.' {
                let start = (0, y);
                let find_exits = find_exits_mundane_way(start, &template);
                if !find_exits.is_empty() {
                    from_left.insert(start, find_exits);
                }
            }

            if template.get(template.width - 1, y) == b'.' {
                let start = (template.width - 1, y);
                let exits = find_exits_mundane_way(start, &template);
                if !exits.is_empty() {
                    from_right.insert(start, exits);
                }
            }
        }

        let room = Room {
            name,
            map,
            template,
            from_left,
            from_top,
            from_right,
            from_bottom,
        };

        rooms[name as usize] = Some(room);
    }

    let base_map = rooms[b'T' as usize].as_ref().unwrap().map.clone();

    let mut width = base_map.width;
    let mut height = base_map.height;

    for _ in 0..8 {
        let mut new_rooms: [Option<Room>; 256] = [const { None }; 256];
        for r in rooms.iter().flatten() {
            new_rooms[r.name as usize] = Some(expand(r, &rooms, width, height));
        }
        rooms = new_rooms;

        width *= base_map.width;
        height *= base_map.height;
    }

    let mut min = u64::MAX;
    for y in 0..base_map.height {
        for start in &rooms[base_map.get(0, y) as usize]
            .as_ref()
            .unwrap()
            .from_left
        {
            let start_map = (0, y);
            let start = (0, y * height + start.0.1);
            for e in find_exits_recursive(
                start_map,
                start,
                Dir::Right,
                &base_map,
                &rooms,
                width,
                height,
            ) {
                if e.next_dir == Dir::Right {
                    min = min.min(e.steps - 1);
                }
            }
        }
    }
    min
}
