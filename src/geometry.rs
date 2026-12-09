#![allow(dead_code)]

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Size {
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn translate(self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }

    pub fn distance_squared(self, other: Point) -> f64 {
        let dx = (self.x - other.x) as f64;
        let dy = (self.y - other.y) as f64;
        dx * dx + dy * dy
    }

    pub fn distance(self, other: Point) -> f64 {
        self.distance_squared(other).sqrt()
    }
}

impl Size {
    pub const fn new(width: i32, height: i32) -> Self {
        Self { width, height }
    }
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn from_corners(a: Point, b: Point) -> Self {
        let x1 = a.x.min(b.x);
        let y1 = a.y.min(b.y);
        let x2 = a.x.max(b.x);
        let y2 = a.y.max(b.y);
        Self {
            x: x1,
            y: y1,
            width: (x2 - x1).max(1),
            height: (y2 - y1).max(1),
        }
    }

    pub fn right(&self) -> i32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.height
    }

    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.x < self.right() && p.y >= self.y && p.y < self.bottom()
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }

    pub fn intersection(&self, other: &Rect) -> Option<Rect> {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = self.right().min(other.right());
        let y2 = self.bottom().min(other.bottom());

        if x2 > x1 && y2 > y1 {
            Some(Rect {
                x: x1,
                y: y1,
                width: x2 - x1,
                height: y2 - y1,
            })
        } else {
            None
        }
    }

    pub fn union(&self, other: &Rect) -> Rect {
        let x1 = self.x.min(other.x);
        let y1 = self.y.min(other.y);
        let x2 = self.right().max(other.right());
        let y2 = self.bottom().max(other.bottom());
        Rect {
            x: x1,
            y: y1,
            width: x2 - x1,
            height: y2 - y1,
        }
    }

    pub fn translate(&self, dx: i32, dy: i32) -> Rect {
        Rect {
            x: self.x + dx,
            y: self.y + dy,
            width: self.width,
            height: self.height,
        }
    }

    pub fn clamp_within(self, bounds: Rect) -> Self {
        let width = self.width.clamp(1, bounds.width.max(1));
        let height = self.height.clamp(1, bounds.height.max(1));
        let x = self.x.clamp(bounds.x, bounds.x + bounds.width - width);
        let y = self.y.clamp(bounds.y, bounds.y + bounds.height - height);
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Format this rectangle as `X,Y WxH` (slurp / `conchy-rec` compatible).
    pub fn format_geometry(&self) -> String {
        format!("{},{} {}x{}", self.x, self.y, self.width, self.height)
    }

    /// Parse a region geometry string in `X,Y WxH` format.
    pub fn parse_geometry(input: &str) -> Result<Self, String> {
        let trimmed = input.trim();
        let mut parts = trimmed.split_whitespace();
        let origin = parts
            .next()
            .ok_or_else(|| "empty geometry string".to_string())?;
        let dims = parts
            .next()
            .ok_or_else(|| format!("missing dimensions in geometry '{trimmed}'"))?;
        if parts.next().is_some() {
            return Err(format!(
                "unexpected trailing tokens in geometry '{trimmed}'"
            ));
        }

        let (x_str, y_str) = origin
            .split_once(',')
            .ok_or_else(|| format!("invalid origin '{origin}', expected 'X,Y'"))?;
        let x: i32 = x_str
            .parse()
            .map_err(|_| format!("invalid X coordinate '{x_str}'"))?;
        let y: i32 = y_str
            .parse()
            .map_err(|_| format!("invalid Y coordinate '{y_str}'"))?;

        let (w_str, h_str) = dims
            .split_once('x')
            .ok_or_else(|| format!("invalid dimensions '{dims}', expected 'WxH'"))?;
        let width: i32 = w_str
            .parse()
            .map_err(|_| format!("invalid width '{w_str}'"))?;
        let height: i32 = h_str
            .parse()
            .map_err(|_| format!("invalid height '{h_str}'"))?;

        if width <= 0 || height <= 0 {
            return Err(format!(
                "geometry dimensions must be positive, got {width}x{height}"
            ));
        }

        Ok(Self {
            x,
            y,
            width,
            height,
        })
    }
}

impl fmt::Display for Rect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}) {}x{}", self.x, self.y, self.width, self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rect_intersection() {
        let r1 = Rect::new(0, 0, 1920, 1080);
        let r2 = Rect::new(1000, 500, 1500, 800);
        let inter = r1.intersection(&r2).unwrap();
        assert_eq!(inter, Rect::new(1000, 500, 920, 580));
    }

    #[test]
    fn test_rect_union() {
        let r1 = Rect::new(0, 0, 1920, 1080);
        let r2 = Rect::new(1920, 0, 2560, 1440);
        let u = r1.union(&r2);
        assert_eq!(u, Rect::new(0, 0, 4480, 1440));
    }

    #[test]
    fn test_format_geometry() {
        assert_eq!(
            Rect::new(100, 200, 1280, 720).format_geometry(),
            "100,200 1280x720"
        );
        assert_eq!(
            Rect::new(0, 0, 1920, 1080).format_geometry(),
            "0,0 1920x1080"
        );
        assert_eq!(
            Rect::new(-1920, 0, 800, 600).format_geometry(),
            "-1920,0 800x600"
        );
    }

    #[test]
    fn test_parse_geometry_valid_and_roundtrip() {
        let rect = Rect::parse_geometry("100,200 1280x720").unwrap();
        assert_eq!(rect, Rect::new(100, 200, 1280, 720));
        assert_eq!(rect.format_geometry(), "100,200 1280x720");

        let neg = Rect::parse_geometry("  -1920,-50   640x480 \n").unwrap();
        assert_eq!(neg, Rect::new(-1920, -50, 640, 480));
        assert_eq!(Rect::parse_geometry(&neg.format_geometry()).unwrap(), neg);
    }

    #[test]
    fn test_parse_geometry_rejects_invalid() {
        assert!(Rect::parse_geometry("").is_err());
        assert!(Rect::parse_geometry("100,200").is_err());
        assert!(Rect::parse_geometry("100 200 300x400").is_err());
        assert!(Rect::parse_geometry("100,200 300x400 extra").is_err());
        assert!(Rect::parse_geometry("100:200 300x400").is_err());
        assert!(Rect::parse_geometry("100,200 300*400").is_err());
        assert!(Rect::parse_geometry("100,200 0x400").is_err());
        assert!(Rect::parse_geometry("100,200 300x0").is_err());
        assert!(Rect::parse_geometry("100,200 -10x400").is_err());
        assert!(Rect::parse_geometry("abc,200 300x400").is_err());
    }
}
