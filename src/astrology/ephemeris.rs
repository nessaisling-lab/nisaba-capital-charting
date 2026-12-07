//! Planetary position calculations using the Ziqpu pure-Rust ephemeris.
//!
//! Provides the same interface as the old swisseph_bridge, but backed by
//! VSOP87 + Meeus math (AnalyticBackend).

use crate::astrology::ephemeris_engine::{
    AnalyticBackend, Body, EclipticPos, Ephemeris, ascendant_mc, julian_day, norm360 as engine_norm360, jd_to_t,
};

pub fn norm360(deg: f64) -> f64 {
    engine_norm360(deg)
}

pub fn jdn_to_t(jdn: f64) -> f64 {
    jd_to_t(jdn)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Planet {
    Sun,
    Moon,
    Mercury,
    Venus,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
    Pluto,
    NorthNode,
    SouthNode,
    Chiron,
}

impl Planet {
    pub fn all() -> &'static [Planet] {
        &[
            Planet::Sun,
            Planet::Moon,
            Planet::Mercury,
            Planet::Venus,
            Planet::Mars,
            Planet::Jupiter,
            Planet::Saturn,
            Planet::Uranus,
            Planet::Neptune,
            Planet::Pluto,
            Planet::NorthNode,
            Planet::SouthNode,
            Planet::Chiron,
        ]
    }

    pub fn name(self) -> &'static str {
        match self {
            Planet::Sun => "Sun",
            Planet::Moon => "Moon",
            Planet::Mercury => "Mercury",
            Planet::Venus => "Venus",
            Planet::Mars => "Mars",
            Planet::Jupiter => "Jupiter",
            Planet::Saturn => "Saturn",
            Planet::Uranus => "Uranus",
            Planet::Neptune => "Neptune",
            Planet::Pluto => "Pluto",
            Planet::NorthNode => "NorthNode",
            Planet::SouthNode => "SouthNode",
            Planet::Chiron => "Chiron",
        }
    }

    pub fn from_name(s: &str) -> Option<Planet> {
        match s {
            "Sun" => Some(Planet::Sun),
            "Moon" => Some(Planet::Moon),
            "Mercury" => Some(Planet::Mercury),
            "Venus" => Some(Planet::Venus),
            "Mars" => Some(Planet::Mars),
            "Jupiter" => Some(Planet::Jupiter),
            "Saturn" => Some(Planet::Saturn),
            "Uranus" => Some(Planet::Uranus),
            "Neptune" => Some(Planet::Neptune),
            "Pluto" => Some(Planet::Pluto),
            "NorthNode" => Some(Planet::NorthNode),
            "SouthNode" => Some(Planet::SouthNode),
            "Chiron" => Some(Planet::Chiron),
            _ => None,
        }
    }

    pub fn to_body(self) -> Option<Body> {
        match self {
            Planet::Sun => Some(Body::Sun),
            Planet::Moon => Some(Body::Moon),
            Planet::Mercury => Some(Body::Mercury),
            Planet::Venus => Some(Body::Venus),
            Planet::Mars => Some(Body::Mars),
            Planet::Jupiter => Some(Body::Jupiter),
            Planet::Saturn => Some(Body::Saturn),
            Planet::Uranus => Some(Body::Uranus),
            Planet::Neptune => Some(Body::Neptune),
            Planet::Pluto => Some(Body::Pluto),
            Planet::NorthNode => Some(Body::TrueNode), // Map NorthNode to TrueNode
            Planet::SouthNode => None, // Calculated manually
            Planet::Chiron => Some(Body::Chiron),
        }
    }
}

pub struct PlanetSnapshot {
    pub planet: Planet,
    pub longitude: f64,
    pub sign: &'static str,
    pub degree: f64,
    pub retrograde: bool,
    pub declination: f64,
}

pub const OBLIQUITY_J2000: f64 = 23.4367;
pub const OUT_OF_BOUNDS_THRESHOLD: f64 = OBLIQUITY_J2000;

pub fn is_out_of_bounds(declination: f64) -> bool {
    declination.abs() > OUT_OF_BOUNDS_THRESHOLD
}

pub fn ecliptic_to_declination(lon_deg: f64, lat_deg: f64) -> f64 {
    let lon = lon_deg.to_radians();
    let lat = lat_deg.to_radians();
    let eps = OBLIQUITY_J2000.to_radians();
    let sin_dec = lat.sin() * eps.cos() + lat.cos() * eps.sin() * lon.sin();
    sin_dec.clamp(-1.0, 1.0).asin().to_degrees()
}

pub fn longitude_to_sign(lon: f64) -> (&'static str, f64) {
    const SIGNS: &[&str] = &[
        "Aries", "Taurus", "Gemini", "Cancer", "Leo", "Virgo", "Libra", "Scorpio", "Sagittarius",
        "Capricorn", "Aquarius", "Pisces",
    ];
    let lon = norm360(lon);
    let index = (lon / 30.0).floor() as usize;
    let degree = lon - index as f64 * 30.0;
    (SIGNS[index.min(11)], degree)
}

pub fn date_to_jdn(year: i32, month: u32, day: u32, hour_ut: f64) -> f64 {
    julian_day(year, month, day, hour_ut)
}

pub fn swe_julday(year: i32, month: u32, day: u32, hour_ut: f64) -> f64 {
    julian_day(year, month, day, hour_ut)
}

fn calc_position(planet: Planet, jd: f64) -> anyhow::Result<(f64, f64, f64)> {
    if planet == Planet::SouthNode {
        let (north_lon, north_speed, north_dec) = calc_position(Planet::NorthNode, jd)?;
        let south_lon = norm360(north_lon + 180.0);
        return Ok((south_lon, north_speed, -north_dec));
    }

    let body = planet.to_body().ok_or_else(|| anyhow::anyhow!("No body mapping for {:?}", planet))?;
    
    let backend = AnalyticBackend;
    let pos = backend.position(body, jd).map_err(|e| anyhow::anyhow!("Ephemeris calc failed: {}", e))?;
    let declination = ecliptic_to_declination(pos.longitude, pos.latitude);
    
    Ok((pos.longitude, pos.speed_lon, declination))
}

pub fn snapshot_all_precise(jdn: f64) -> Vec<PlanetSnapshot> {
    let mut results = Vec::with_capacity(13);
    for &planet in Planet::all() {
        if let Ok((longitude, speed, declination)) = calc_position(planet, jdn) {
            let (sign, degree) = longitude_to_sign(longitude);
            let retrograde = match planet {
                Planet::Sun | Planet::Moon => false,
                _ => speed < 0.0,
            };
            results.push(PlanetSnapshot {
                planet,
                longitude,
                sign,
                degree,
                retrograde,
                declination,
            });
        }
    }
    results
}

pub fn snapshot_all(jdn: f64) -> Vec<PlanetSnapshot> {
    snapshot_all_precise(jdn)
}

pub fn longitude_speed(planet: Planet, jdn: f64) -> Option<f64> {
    calc_position(planet, jdn).ok().map(|(_, speed, _)| speed)
}

pub fn declination(planet: Planet, jdn: f64) -> Option<f64> {
    calc_position(planet, jdn).ok().map(|(_, _, dec)| dec)
}

pub fn calc_sun_longitude_for_search(jd: f64) -> Option<f64> {
    calc_position(Planet::Sun, jd).ok().map(|(lon, _, _)| lon)
}

pub fn calc_planet_longitude_for_search(planet: Planet, jd: f64) -> Option<f64> {
    calc_position(planet, jd).ok().map(|(lon, _, _)| lon)
}

// ---------------------------------------------------------------------------
// House cusps + angles
// ---------------------------------------------------------------------------

pub const NYSE_LAT: f64 = 40.7128;
pub const NYSE_LON: f64 = -74.0060;

pub struct HouseData {
    pub cusps: [f64; 12],
    pub ascendant: f64,
    pub mc: f64,
}

pub fn compute_houses(jdn: f64, lat: f64, lon: f64) -> anyhow::Result<HouseData> {
    let (ascendant, mc) = ascendant_mc(jdn, lat, lon);
    
    // Whole Sign house system: 1st house cusp is 0° of the Ascendant's sign.
    // E.g. if Asc is Sagittarius 15° (lon=255), 1st cusp is Sagittarius 0° (lon=240).
    let asc_sign_idx = (ascendant / 30.0).floor() as usize;
    let mut cusps = [0.0; 12];
    for i in 0..12 {
        let sign_idx = (asc_sign_idx + i) % 12;
        cusps[i] = sign_idx as f64 * 30.0;
    }

    Ok(HouseData {
        cusps,
        ascendant,
        mc,
    })
}

pub fn compute_houses_nyse(jdn: f64) -> anyhow::Result<HouseData> {
    compute_houses(jdn, NYSE_LAT, NYSE_LON)
}

pub fn moon_phase_angle(jdn: f64) -> f64 {
    let moon = calc_position(Planet::Moon, jdn).unwrap().0;
    let sun = calc_position(Planet::Sun, jdn).unwrap().0;
    norm360(moon - sun)
}

pub fn moon_phase_name(angle: f64) -> &'static str {
    match angle as u32 {
        0..=29 => "New Moon",
        30..=89 => "Waxing Crescent",
        90..=119 => "First Quarter",
        120..=179 => "Waxing Gibbous",
        180..=209 => "Full Moon",
        210..=269 => "Waning Gibbous",
        270..=299 => "Last Quarter",
        300..=359 => "Waning Crescent",
        _ => "New Moon",
    }
}
