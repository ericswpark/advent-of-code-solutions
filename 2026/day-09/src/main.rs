use std::collections::VecDeque;

use helpers::*;

use crate::Direction::*;
use crate::Type::*;

mod tests;

aoc_main!();

// Macro for map between tile type and input char
macro_rules! tile_types {
    ($($variant:ident => $ch: literal),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum Type {
            $($variant),*
        }

        impl TryFrom<char> for Type {
            type Error = &'static str;

            fn try_from(c: char) -> Result<Self, Self::Error> {
                match c {
                    $($ch => Ok(Self::$variant),)*
                    _ => Err("invalid map tile type"),
                }
            }
        }

        impl From<Type> for char {
            fn from(t: Type) -> Self {
                match t {
                    $(Type::$variant => $ch,)*
                }
            }
        }
    };
}

tile_types! {
    Obstruction => '#',
    Damaged => '.',
    Vertical => '|',
    Horizontal => '-',
    LeftTopCorner => 'F',
    RightTopCorner => '7',
    LeftBottomCorner => 'L',
    RightBottomCorner => 'J',
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Type {
    // See if the given neighbor (self) is connectable given direction from origin
    fn connectable(self, direction: Direction) -> bool {
        if self == Damaged {
            return true;
        }
        match direction {
            Direction::Left => [LeftTopCorner, Horizontal, LeftBottomCorner].contains(&self),
            Direction::Right => [RightTopCorner, Horizontal, RightBottomCorner].contains(&self),
            Direction::Up => [LeftTopCorner, Vertical, RightTopCorner].contains(&self),
            Direction::Down => [LeftBottomCorner, Vertical, RightBottomCorner].contains(&self),
        }
    }

    fn get_print_time(self) -> usize {
        match self {
            // Can't print those
            Obstruction | Damaged => 0,
            Vertical => 2,
            Horizontal => 3,
            LeftTopCorner => 5,
            RightTopCorner => 7,
            LeftBottomCorner => 11,
            RightBottomCorner => 13,
        }
    }
}

struct Map(Vec<Vec<Type>>);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Coordinate {
    x: usize,
    y: usize,
}

type Cell = (Type, Coordinate);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Neighbors {
    left: Option<Cell>,
    right: Option<Cell>,
    up: Option<Cell>,
    down: Option<Cell>,
}

fn connectable_count(connectables: (bool, bool, bool, bool)) -> usize {
    [
        connectables.0,
        connectables.1,
        connectables.2,
        connectables.3,
    ]
    .iter()
    .filter(|&f| *f)
    .count()
}

impl Map {
    #[allow(unused)]
    fn print(&self) {
        self.0.iter().for_each(|row| {
            row.iter().for_each(|&tile| print!("{}", char::from(tile)));
            println!();
        });
    }

    fn get_damaged_count(&self) -> usize {
        self.0
        .iter()
        .map(|row| row.iter().filter(|&t| *t == Damaged).count())
        .sum()
    }

    fn get_valid_neighbor_indices(&self, coordinate: Coordinate) -> Vec<Coordinate> {
        let Coordinate { x, y } = coordinate;

        if x >= self.0.len() || y >= self.0[x].len() {
            return vec![];
        }

        [
            (x.checked_sub(1), Some(y)),
            (Some(x), y.checked_sub(1)),
            (Some(x), y.checked_add(1)),
            (x.checked_add(1), Some(y)),
        ]
        .iter()
        .map(|(x, y)| {
            if let Some(x) = *x
                && let Some(y) = *y
                && let Some(row) = self.0.get(x)
                && row.get(y).is_some()
            {
                return Some(Coordinate { x, y });
            }
            None
        })
        .filter_map(|f| f)
        .collect()
    }

    fn get(&self, coordinate: Coordinate) -> Option<Type> {
        let Coordinate { x, y } = coordinate;
        self.0.get(x).and_then(|row| row.get(y).copied())
    }

    fn get_cell(&self, coordinate: Coordinate) -> Option<Cell> {
        self.get(coordinate).and_then(|t| Some((t, coordinate)))
    }

    fn set(&mut self, coordinate: Coordinate, new_type: Type) {
        let Coordinate { x, y } = coordinate;
        self.0[x][y] = new_type;
    }

    fn get_neighbors(&self, coordinate: Coordinate) -> Neighbors {
        let Coordinate { x, y } = coordinate;

        let left = if y > 0 {
            self.get_cell(Coordinate { x, y: y - 1 })
        } else {
            None
        };
        let right = self.get_cell(Coordinate { x, y: y + 1 });
        let up = if x > 0 {
            self.get_cell(Coordinate { x: x - 1, y })
        } else {
            None
        };
        let down = self.get_cell(Coordinate { x: x + 1, y });

        Neighbors {
            left,
            right,
            up,
            down,
        }
    }

    fn get_connectables(&self, neighbors: Neighbors) -> (bool, bool, bool, bool) {
        (
            neighbors
                .left
                .map_or(false, |left| left.0.connectable(Left)),
            neighbors
                .right
                .map_or(false, |right| right.0.connectable(Right)),
            neighbors.up.map_or(false, |up| up.0.connectable(Up)),
            neighbors
                .down
                .map_or(false, |down| down.0.connectable(Down)),
        )
    }

    fn get_new_tile(&self, coordinate: Coordinate) -> Type {
        let neighbors = self.get_neighbors(coordinate);

        let (mut left_connectable, mut right_connectable, mut up_connectable, mut down_connectable) =
            self.get_connectables(neighbors);

        // We have more than 2 connectable neighbors
        if connectable_count((
            left_connectable,
            right_connectable,
            up_connectable,
            down_connectable,
        )) > 2
        {
            // If we can ignore the damaged ones and get the count down to 2, we can connect this trace
            if let Some(left) = neighbors.left
                && left.0 == Damaged
            {
                left_connectable = false;
            }
            if let Some(right) = neighbors.right
                && right.0 == Damaged
            {
                right_connectable = false;
            }
            if let Some(up) = neighbors.up
                && up.0 == Damaged
            {
                up_connectable = false;
            }
            if let Some(down) = neighbors.down
                && down.0 == Damaged
            {
                down_connectable = false;
            }
        }

        self.get_new_shape_from_conditions((
            left_connectable,
            right_connectable,
            up_connectable,
            down_connectable,
        ))
    }

    fn get_new_shape_from_conditions(
        &self,
        (left_connectable, right_connectable, up_connectable, down_connectable): (
            bool,
            bool,
            bool,
            bool,
        ),
    ) -> Type {
        // Unknowable
        if connectable_count((
            left_connectable,
            right_connectable,
            up_connectable,
            down_connectable,
        )) != 2
        {
            return Damaged;
        }

        if down_connectable && right_connectable {
            return LeftTopCorner;
        }

        if up_connectable && right_connectable {
            return LeftBottomCorner;
        }

        if left_connectable && down_connectable {
            return RightTopCorner;
        }

        if left_connectable && up_connectable {
            return RightBottomCorner;
        }

        if left_connectable && right_connectable {
            return Horizontal;
        }

        if left_connectable && down_connectable {
            return RightTopCorner;
        }

        if left_connectable && up_connectable {
            return RightBottomCorner;
        }

        if right_connectable && up_connectable {
            return LeftBottomCorner;
        }

        if right_connectable && down_connectable {
            return LeftTopCorner;
        }

        if up_connectable && down_connectable {
            return Vertical;
        }

        unreachable!("ran out of neighbor cases, this is not possible?")
    }

    // Part 2 strat: given our current position, follow the routable neighbor
    // and see if they end up in one of the two damaged slots
    fn track_new_tile(&self, coordinate: Coordinate) -> Type {
        let neighbors = self.get_neighbors(coordinate);

        let (mut left_connectable, mut right_connectable, mut up_connectable, mut down_connectable) =
            self.get_connectables(neighbors);

        if connectable_count((
            left_connectable,
            right_connectable,
            up_connectable,
            down_connectable,
        )) == 3
        {
            // Find the piece we can trace through
            let non_damaged_neighbor = if left_connectable && neighbors.left.unwrap().0 != Damaged {
                neighbors.left.unwrap()
            } else if right_connectable && neighbors.right.unwrap().0 != Damaged {
                neighbors.right.unwrap()
            } else if up_connectable && neighbors.up.unwrap().0 != Damaged {
                neighbors.up.unwrap()
            } else if down_connectable && neighbors.down.unwrap().0 != Damaged {
                neighbors.down.unwrap()
            } else {
                // All connectable neighbors are damaged, don't solve this
                return self.get(coordinate).unwrap();
            };

            // Find which damaged spot it ends out of
            let damaged_ending = self.trace(coordinate, non_damaged_neighbor.1);
            println!("damaged ending is {:?}", damaged_ending);

            // If the damaged spot we came out of is our neighbor, connecting there would cause a loop
            // So exclude it from consideration
            if left_connectable && neighbors.left.unwrap().1 == damaged_ending {
                left_connectable = false;
            } else if right_connectable && neighbors.right.unwrap().1 == damaged_ending {
                right_connectable = false;
            } else if up_connectable && neighbors.up.unwrap().1 == damaged_ending {
                up_connectable = false;
            } else if down_connectable && neighbors.down.unwrap().1 == damaged_ending {
                down_connectable = false
            };

            // If we still have three connectable neighbors after this, we can't determine this spot yet
            if connectable_count((
                left_connectable,
                right_connectable,
                up_connectable,
                down_connectable,
            )) == 3 {
                println!("not solvable yet, skipping..");
                return self.get(coordinate).unwrap();
            }
        }

        println!("getting new shape with following: {:?}", (
            left_connectable,
            right_connectable,
            up_connectable,
            down_connectable,
        ));
        self.get_new_shape_from_conditions((
            left_connectable,
            right_connectable,
            up_connectable,
            down_connectable,
        ))
    }

    fn trace(&self, from_coord: Coordinate, start_coord: Coordinate) -> Coordinate {
        let mut current_coord = start_coord;
        let mut prev_coord = from_coord;

        while self.get(current_coord).unwrap() != Damaged {
            let current_type = self.get(current_coord).unwrap();
            let current_coord_backup = current_coord;

            match current_type {
                Obstruction => panic!("ended up in bad state while tracing loop"),
                Damaged => unreachable!(),
                Vertical => {
                    if prev_coord.x + 1 == current_coord.x {
                        current_coord.x += 1;
                    } else {
                        current_coord.x -= 1;
                    }
                }
                Horizontal => {
                    if prev_coord.y + 1 == current_coord.y {
                        current_coord.y += 1;
                    } else {
                        current_coord.y -= 1;
                    }
                }
                LeftTopCorner => {
                    if current_coord.x + 1 == prev_coord.x {
                        current_coord.y += 1;
                    } else {
                        current_coord.x += 1;
                    }
                }
                RightTopCorner => {
                    if prev_coord.y + 1 == current_coord.y {
                        current_coord.x += 1;
                    } else {
                        current_coord.y -= 1;
                    }
                }
                LeftBottomCorner => {
                    if prev_coord.x + 1 == current_coord.x {
                        current_coord.y += 1;
                    } else {
                        current_coord.x -= 1;
                    }
                }
                RightBottomCorner => {
                    if prev_coord.x + 1 == current_coord.x {
                        current_coord.y -= 1;
                    } else {
                        current_coord.x -= 1;
                    }
                }
            }

            prev_coord = current_coord_backup;
        }

        current_coord
    }
}

// First fill out the map using part 1 logic: tiles that *must* be a certain piece
fn build_surefire_map(map: &mut Map) {
    let mut queue = build_initial_queue(&map);

    while !queue.is_empty() {
        // Take out one from queue to evaluate
        let current_tile_coordinate = queue.pop_front().unwrap();
        let current_tile = map.get(current_tile_coordinate).unwrap();

        // Perhaps a previous iteration already solved this
        if current_tile != Damaged { continue; }

        // Check neighbors and see which ones connect
        let new_tile = map.get_new_tile(current_tile_coordinate);

        if current_tile != new_tile {
            map.set(current_tile_coordinate, new_tile);

            // Since this tile was affected, evaluate all damaged neighbors again
            map.get_valid_neighbor_indices(current_tile_coordinate)
                .iter()
                .filter(|&c| {
                    let tile = map.get(*c);
                    tile.is_some() && tile.unwrap() == Damaged
                })
                .for_each(|&c| queue.push_back(c));
        }
    }
}

// Part 2 strat to fill the rest of the map
fn build_tracked_map(map: &mut Map) {
    let mut queue = build_initial_queue(&map);

    while !queue.is_empty() {
        // Take out one from queue to evaluate
        let current_tile_coordinate = queue.pop_front().unwrap();
        let current_tile = map.get(current_tile_coordinate).unwrap();

        // Perhaps a previous iteration already solved this
        if current_tile != Damaged { continue; }

        println!("queue has {} entries, working...", queue.len());
        println!("Current coordinate: {:?}", current_tile_coordinate);

        // Check neighbors and see which ones connect
        let new_tile = map.track_new_tile(current_tile_coordinate);

        if current_tile != new_tile {
            map.set(current_tile_coordinate, new_tile);

            // Since this tile was affected, evaluate all damaged neighbors again
            map.get_valid_neighbor_indices(current_tile_coordinate)
                .iter()
                .filter(|&c| {
                    let tile = map.get(*c);
                    tile.is_some() && tile.unwrap() == Damaged
                })
                .for_each(|&c| queue.push_back(c));
            println!("found new shape");
        } else {
            println!("failed to find shape");
        }

        map.print();
    }
}

// Calculate total print time from given map
fn get_print_time(map: &Map) -> usize {
    map.0
        .iter()
        .enumerate()
        .map(|(x, row)| {
            row.iter()
                .enumerate()
                .map(|(y, tile)| tile.get_print_time() * (1 + x + 1000 * y))
                .sum::<usize>()
        })
        .sum()
}

fn part_1(input: &[String]) -> usize {
    let mut map = parse_map(input);
    build_surefire_map(&mut map);
    get_print_time(&map)
}

fn part_2(input: &[String]) -> usize {
    let mut map = parse_map(input);

    while map.get_damaged_count() != 0 {
        println!("surefire strat start");
        build_surefire_map(&mut map);

        println!("tracked strat start");
        build_tracked_map(&mut map);
    }

    assert_eq!(map.get_damaged_count(), 0);
    get_print_time(&map)
}

fn parse_map(input: &[String]) -> Map {
    Map(input
        .iter()
        .map(|line| line.chars().map(|c| Type::try_from(c).unwrap()).collect())
        .collect())
}

fn build_initial_queue(map: &Map) -> VecDeque<Coordinate> {
    let mut queue = VecDeque::new();
    map.0.iter().enumerate().for_each(|(x, row)| {
        row.iter().enumerate().for_each(|(y, &tile)| {
            if tile == Damaged {
                queue.push_back(Coordinate { x, y });
            }
        });
    });
    queue
}
