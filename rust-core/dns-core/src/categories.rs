//! Category definitions for DNS filtering
//!
//! 16 categories as specified in ARCHITECTURE.md:
//! Adult, Child Safety, Malware, Phishing, Scam, Ads, Trackers, Social,
//! Streaming, Gaming, Gambling, Proxy&VPN, Encrypted DNS, Safe Search, Educational, Custom

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Category bitflags for efficient storage and matching
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u16)]
pub enum Category {
    Adult = 1 << 0,
    ChildSafety = 1 << 1,
    Malware = 1 << 2,
    Phishing = 1 << 3,
    Scam = 1 << 4,
    Ads = 1 << 5,
    Trackers = 1 << 6,
    Social = 1 << 7,
    Streaming = 1 << 8,
    Gaming = 1 << 9,
    Gambling = 1 << 10,
    ProxyVpn = 1 << 11,
    EncryptedDns = 1 << 12,
    SafeSearch = 1 << 13,
    Educational = 1 << 14,
    Custom = 1 << 15,
}

impl Category {
    /// All categories as a slice
    pub const ALL: [Self; 16] = [
        Self::Adult,
        Self::ChildSafety,
        Self::Malware,
        Self::Phishing,
        Self::Scam,
        Self::Ads,
        Self::Trackers,
        Self::Social,
        Self::Streaming,
        Self::Gaming,
        Self::Gambling,
        Self::ProxyVpn,
        Self::EncryptedDns,
        Self::SafeSearch,
        Self::Educational,
        Self::Custom,
    ];

    /// Get the bit value
    #[must_use]
    pub const fn bit(self) -> u16 {
        self as u16
    }

    /// Get the index (0-15)
    #[must_use]
    pub const fn index(self) -> usize {
        (self as u16).trailing_zeros() as usize
    }

    /// Get the display name
    #[must_use]
    pub const fn name(self) -> &'static str {
        CATEGORY_NAMES[self.index()]
    }

    /// Parse from string (case-insensitive)
    #[must_use]
    pub fn from_str(s: &str) -> Option<Self> {
        let s = s.to_lowercase().replace([' ', '&', '-'], "");
        match s.as_str() {
            "adult" => Some(Self::Adult),
            "childsafety" | "child" => Some(Self::ChildSafety),
            "malware" => Some(Self::Malware),
            "phishing" => Some(Self::Phishing),
            "scam" => Some(Self::Scam),
            "ads" | "advertising" => Some(Self::Ads),
            "trackers" | "tracking" => Some(Self::Trackers),
            "social" => Some(Self::Social),
            "streaming" => Some(Self::Streaming),
            "gaming" => Some(Self::Gaming),
            "gambling" => Some(Self::Gambling),
            "proxyvpn" | "proxy" | "vpn" => Some(Self::ProxyVpn),
            "encrypteddns" | "encrypted" | "doh" | "dot" | "doq" => Some(Self::EncryptedDns),
            "safesearch" => Some(Self::SafeSearch),
            "educational" | "education" => Some(Self::Educational),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}

impl FromStr for Category {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str(s).ok_or(())
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Category names for display (matches ARCHITECTURE.md order)
pub const CATEGORY_NAMES: [&str; 16] = [
    "Adult",
    "Child Safety",
    "Malware",
    "Phishing",
    "Scam",
    "Ads",
    "Trackers",
    "Social",
    "Streaming",
    "Gaming",
    "Gambling",
    "Proxy&VPN",
    "Encrypted DNS",
    "Safe Search",
    "Educational",
    "Custom",
];

/// A set of categories using bitflags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CategorySet(u16);

impl CategorySet {
    pub const EMPTY: Self = Self(0);
    pub const ALL: Self = Self(0xFFFF);

    #[must_use]
    pub const fn new() -> Self {
        Self::EMPTY
    }

    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    #[must_use]
    pub const fn bits(self) -> u16 {
        self.0
    }

    pub const fn insert(&mut self, category: Category) {
        self.0 |= category.bit();
    }

    pub const fn remove(&mut self, category: Category) {
        self.0 &= !category.bit();
    }

    #[must_use]
    pub const fn contains(self, category: Category) -> bool {
        (self.0 & category.bit()) != 0
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    #[must_use]
    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    #[must_use]
    pub const fn iter(self) -> CategoryIter {
        CategoryIter {
            bits: self.0,
            index: 0,
        }
    }

    #[must_use]
    pub const fn count(self) -> u32 {
        self.0.count_ones()
    }
}

impl fmt::Display for CategorySet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = self.iter().map(Category::name).collect();
        write!(f, "[{}]", names.join(", "))
    }
}

impl From<Category> for CategorySet {
    fn from(c: Category) -> Self {
        let mut set = Self::EMPTY;
        set.insert(c);
        set
    }
}

impl FromIterator<Category> for CategorySet {
    fn from_iter<T: IntoIterator<Item = Category>>(iter: T) -> Self {
        let mut set = Self::EMPTY;
        for c in iter {
            set.insert(c);
        }
        set
    }
}

/// Iterator over categories in a `CategorySet`
pub struct CategoryIter {
    bits: u16,
    index: usize,
}

impl Iterator for CategoryIter {
    type Item = Category;

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < 16 {
            let bit = 1u16 << self.index;
            self.index += 1;
            if (self.bits & bit) != 0 {
                // SAFETY: bit is a valid Category value (1<<0 through 1<<15)
                return Some(unsafe { std::mem::transmute::<u16, Category>(bit) });
            }
        }
        None
    }
}
