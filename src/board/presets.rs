use ratatui::style::Color;

use crate::{
    board::Grid,
    constants::{COLUMNS, ROWS},
};

const fn build_grid<const R: usize>(rows: [[Option<Color>; COLUMNS as usize]; R]) -> Grid {
    assert!(
        R <= ROWS as usize,
        "Grid row count must be less than or equal to ROWS (22). Reduce the number of rows to at most 22."
    );
    let mut grid = [[None; COLUMNS as usize]; ROWS as usize];
    let start_row = (ROWS as usize).saturating_sub(R);
    let mut r = 0;
    while r < R {
        let mut c = 0;
        while c < COLUMNS as usize {
            grid[start_row + r][c] = rows[r][c];
            c += 1;
        }
        r += 1;
    }
    grid
}

macro_rules! make_grid {
    (@cell x) => { Some(ratatui::style::Color::DarkGray) };
    (@cell i) => { Some(ratatui::style::Color::Cyan) };
    (@cell o) => { Some(ratatui::style::Color::Yellow) };
    (@cell t) => { Some(ratatui::style::Color::Magenta) };
    (@cell s) => { Some(ratatui::style::Color::Green) };
    (@cell z) => { Some(ratatui::style::Color::Red) };
    (@cell j) => { Some(ratatui::style::Color::Blue) };
    (@cell l) => { Some(ratatui::style::Color::Rgb(255, 127, 0)) };
    (@cell .) => { None };
    (@cell X) => { compile_error!("Replace 'X' with 'x'.") };
    (@cell I) => { compile_error!("Replace 'I' with 'i'.") };
    (@cell O) => { compile_error!("Replace 'O' with 'o'.") };
    (@cell T) => { compile_error!("Replace 'T' with 't'.") };
    (@cell S) => { compile_error!("Replace 'S' with 's'.") };
    (@cell Z) => { compile_error!("Replace 'Z' with 'z'.") };
    (@cell J) => { compile_error!("Replace 'J' with 'j'.") };
    (@cell L) => { compile_error!("Replace 'L' with 'l'.") };
    (@cell $other:tt) => {
        compile_error!("Invalid cell token: characters must be space-separated and strictly lowercase (e.g. 'x', 'i', 'o', 't', 's', 'z', 'j', 'l', '.').")
    };

    (@row $c0:tt $c1:tt $c2:tt $c3:tt $c4:tt $c5:tt $c6:tt $c7:tt $c8:tt $c9:tt) => {
        [
            make_grid!(@cell $c0),
            make_grid!(@cell $c1),
            make_grid!(@cell $c2),
            make_grid!(@cell $c3),
            make_grid!(@cell $c4),
            make_grid!(@cell $c5),
            make_grid!(@cell $c6),
            make_grid!(@cell $c7),
            make_grid!(@cell $c8),
            make_grid!(@cell $c9),
        ]
    };
    (@row $($other:tt)*) => {
        compile_error!("Each row must have exactly 10 space-separated cells (COLUMNS).")
    };

    ( $( [ $( $cell:tt )* ] ),* $(,)? ) => {
        {
            const GRID: $crate::board::Grid = build_grid([
                $(
                    make_grid!(@row $( $cell )*),
                )*
            ]);
            GRID
        }
    };
}

pub fn t_spin_double() -> Grid {
    make_grid![
        [x x x x . x . x x x],
        [x x x x . . . x x x],
        [x x x x x x x x x x],
    ]
}

pub fn t_spin_triple() -> Grid {
    make_grid![
        [x x x x . . x x x x],
        [x x x x . x x x x x],
        [x x x x . x x x x x],
        [x x x x . . x x x x],
    ]
}

pub fn quad_clear() -> Grid {
    make_grid![
        [x x x x x x x x x .],
        [x x x x x x x x x .],
        [x x x x x x x x x .],
        [x x x x x x x x x .],
    ]
}

pub fn l_spin() -> Grid {
    make_grid![
        [x x x x . . x x x x],
        [x x x x . x x x x x],
        [x x x x . . x x x x],
    ]
}

pub fn j_spin() -> Grid {
    make_grid![
        [x x x x . . x x x x],
        [x x x x x . x x x x],
        [x x x x . . x x x x],
    ]
}

pub fn s_spin() -> Grid {
    make_grid![
        [x x x x . . x x x x],
        [x x x . . x x x x x],
        [x x x x . . x x x x],
    ]
}

pub fn z_spin() -> Grid {
    make_grid![
        [x x x x . . x x x x],
        [x x x x x . . x x x],
        [x x x x . . x x x x],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_grid_dimensions() {
        let grid = make_grid![
            [x x x x x x x . . .],
            [x . . . . . x . . .],
            [x x x x x x x . . .],
        ];
        assert_eq!(grid.len(), ROWS as usize);
        assert_eq!(grid[0].len(), COLUMNS as usize);
        assert_eq!(grid[ROWS as usize - 1][0], Some(Color::DarkGray));
        assert_eq!(grid[ROWS as usize - 2][1], None);
        assert_eq!(grid[0][0], None);
    }

    #[test]
    fn test_make_grid_color_tokens() {
        let grid = make_grid![
            [x i o t s z j l . .],
        ];
        let last_row = &grid[ROWS as usize - 1];
        assert_eq!(last_row[0], Some(Color::DarkGray));
        assert_eq!(last_row[1], Some(Color::Cyan));
        assert_eq!(last_row[2], Some(Color::Yellow));
        assert_eq!(last_row[3], Some(Color::Magenta));
        assert_eq!(last_row[4], Some(Color::Green));
        assert_eq!(last_row[5], Some(Color::Red));
        assert_eq!(last_row[6], Some(Color::Blue));
        assert_eq!(last_row[7], Some(Color::Rgb(255, 127, 0)));
        assert_eq!(last_row[8], None);
        assert_eq!(last_row[9], None);
    }

    #[test]
    fn test_presets_valid() {
        let tsd = t_spin_double();
        assert_eq!(tsd.len(), 22);
        assert_eq!(tsd[21][0], Some(Color::DarkGray));
        assert_eq!(tsd[20][4], None);
    }

    #[test]
    fn test_max_columns_and_rows_boundary() {
        let grid = make_grid![
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
            [x x x x x x x x x x],
        ];
        assert_eq!(grid.len(), 22);
        assert_eq!(grid[0][0], Some(Color::DarkGray));
        assert_eq!(grid[21][9], Some(Color::DarkGray));
    }

    #[test]
    fn test_panic_message_when_exceeding_rows() {
        let result = std::panic::catch_unwind(|| {
            build_grid([[None; 10]; 23]);
        });
        assert!(result.is_err());
        let panic_msg = result.unwrap_err();
        let msg = panic_msg.downcast_ref::<&str>().unwrap();
        assert!(msg.contains("Grid row count must be less than or equal to ROWS (22)"));
    }
}
