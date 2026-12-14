use std::collections::VecDeque;

use helpers::*;

use crate::Direction::*;
use crate::Type::*;

mod tests;

aoc_main!();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Type {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    LeftTopCorner,
    RightTopCorner,
    LeftBottomCorner,
    RightBottomCorner,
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
        match direction {
            Direction::Left => [LeftTopCorner, Horizontal, LeftBottomCorner].contains(&self),
            Direction::Right => [RightTopCorner, Horizontal, RightBottomCorner].contains(&self),
            Direction::Up => [LeftTopCorner, Vertical, RightTopCorner].contains(&self),
            Direction::Down => [LeftBottomCorner, Vertical, RightBottomCorner].contains(&self),
        }
    }

    // See if the given neighbor (self) is connectable given direction from origin
    // and the origin being a corner piece
    fn corner_connectable(self, direction: Direction) -> bool {
        if self == Damaged {
            return true;
        }
        self.connectable(direction)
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

impl TryFrom<char> for Type {
    type Error = &'static str;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '#' => Ok(Obstruction),
            '.' => Ok(Damaged),
            '|' => Ok(Vertical),
            '-' => Ok(Horizontal),
            'F' => Ok(LeftTopCorner),
            '7' => Ok(RightTopCorner),
            'L' => Ok(LeftBottomCorner),
            'J' => Ok(RightBottomCorner),
            _ => Err("invalid map tile type"),
        }
    }
}

impl From<Type> for char {
    fn from(t: Type) -> Self {
        match t {
            Obstruction => '#',
            Damaged => '.',
            Vertical => '|',
            Horizontal => '-',
            LeftTopCorner => 'F',
            RightTopCorner => '7',
            LeftBottomCorner => 'L',
            RightBottomCorner => 'J',
        }
    }
}

struct Map(Vec<Vec<Type>>);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Coordinate {
    x: usize,
    y: usize,
}

impl Map {
    #[allow(unused)]
    fn print(&self) {
        self.0.iter().for_each(|row| {
            row.iter().for_each(|&tile| print!("{}", char::from(tile)));
            println!();
        });
    }

    fn get_valid_neighbor_indices(&self, coordinate: Coordinate) -> Vec<Coordinate> {
        let Coordinate { x, y } = coordinate;

        if x >= self.0.len() || y >= self.0[x].len() {
            return vec![];
        }

        [
            (x.checked_sub(1), Some(y)),
            (x.checked_sub(1), y.checked_sub(1)),
            (Some(x), y.checked_add(1)),
            (x.checked_add(1), y.checked_add(1)),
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

    fn get(&self, coordinate: Coordinate) -> Option<&Type> {
        let Coordinate { x, y } = coordinate;
        self.0.get(x).and_then(|row| row.get(y))
    }

    fn set(&mut self, coordinate: Coordinate, new_type: Type) {
        let Coordinate { x, y } = coordinate;
        self.0[x][y] = new_type;
    }

    fn get_new_tile(&self, coordinate: Coordinate) -> Type {
        let Coordinate { x, y } = coordinate;

        let left = if y > 0 {
            self.get(Coordinate { x, y: y - 1 })
        } else {
            None
        };
        let right = self.get(Coordinate { x, y: y + 1 });
        let top = if x > 0 {
            self.get(Coordinate { x: x - 1, y })
        } else {
            None
        };
        let bottom = self.get(Coordinate { x: x + 1, y });

        if x == 0
            && y == 0
            && (bottom.unwrap().corner_connectable(Down)
                && right.unwrap().corner_connectable(Right))
        {
            return LeftTopCorner;
        }

        if x == self.0.len() - 1
            && y == 0
            && (top.unwrap().corner_connectable(Up) && right.unwrap().corner_connectable(Right))
        {
            return LeftBottomCorner;
        }

        if x == 0
            && y == self.0[x].len() - 1
            && (left.unwrap().corner_connectable(Left) && bottom.unwrap().corner_connectable(Down))
        {
            return RightTopCorner;
        }

        if x == self.0.len() - 1
            && y == self.0[x].len() - 1
            && (left.unwrap().corner_connectable(Left) && top.unwrap().corner_connectable(Up))
        {
            return RightBottomCorner;
        }

        // General connection cases
        if let Some(left) = left
            && let Some(right) = right
            && left.connectable(Left)
            && right.connectable(Right)
        {
            return Horizontal;
        }

        if let Some(left) = left
            && let Some(bottom) = bottom
            && left.connectable(Left)
            && bottom.connectable(Down)
        {
            return RightTopCorner;
        }

        if let Some(left) = left
            && let Some(top) = top
            && left.connectable(Left)
            && top.connectable(Up)
        {
            return RightBottomCorner;
        }

        if let Some(right) = right
            && let Some(top) = top
            && right.connectable(Right)
            && top.connectable(Up)
        {
            return LeftBottomCorner;
        }

        if let Some(right) = right
            && let Some(bottom) = bottom
            && right.connectable(Right)
            && bottom.connectable(Down)
        {
            return LeftTopCorner;
        }

        if let Some(top) = top
            && let Some(bottom) = bottom
            && top.connectable(Up)
            && bottom.connectable(Down)
        {
            return Vertical;
        }

        // We don't know
        Damaged
    }
}

fn part_1(input: &[String]) -> usize {
    let mut map = parse_map(input);
    let mut queue = build_initial_queue(&map);

    while !queue.is_empty() {
        // Take out one from queue to evaluate
        let current_tile_coordinate = queue.pop_front().unwrap();
        let current_tile = *map.get(current_tile_coordinate).unwrap();

        // Check neighbors and see which ones connect
        let new_tile = map.get_new_tile(current_tile_coordinate);

        if current_tile != new_tile {
            map.set(current_tile_coordinate, new_tile);

            // Since this tile was affected, evaluate all damaged neighbors again
            map.get_valid_neighbor_indices(current_tile_coordinate)
                .iter()
                .filter(|&c| {
                    let tile = map.get(*c);
                    tile.is_some() && *tile.unwrap() == Damaged
                })
                .for_each(|&c| queue.push_back(c));
        }
    }

    println!("finished map:");
    map.print();

    // Calculate total print time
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

fn part_2(input: &[String]) -> String {
    todo!();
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
