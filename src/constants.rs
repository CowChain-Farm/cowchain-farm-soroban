//! Timing, pricing and feeding constants for the Cowchain Farm contract.
//!
//! Ledger counts assume a five second close time. Values expressed in XLM are converted to
//! stroops (1 XLM = 10_000_000 stroops) at the point of use.

/// Number of stroops in one XLM.
pub const STROOPS_PER_XLM: i128 = 10_000_000;

/// Placeholder password that guards first-time initialization.
///
/// Replace this value before deploying, or deploy behind a contract that controls initialization.
pub const INIT_PASSWORD: &str = "9p2Vx4Dr8wp365n7C5rB42xN9";

/// Minimum native token balance a player must retain after buying a cow.
///
/// 1.5 XLM: the Stellar account reserve (1 XLM) plus a buffer for operation fees (0.5 XLM).
pub const MINIMUM_USER_BALANCE_STROOPS: i128 = 15_000_000;

// Ledger approximate number for certain period.
// Assuming ledger closed time is 5 seconds/ledger.
//
pub const LEDGER_AMOUNT_IN_24_HOURS: u32 = 17280;
pub const LEDGER_AMOUNT_IN_3_DAYS: u32 = 51840;
pub const LEDGER_AMOUNT_IN_1_WEEK: u32 = 120960;
pub const LEDGER_AMOUNT_IN_1_MONTH: u32 = 483840;

// Cow price based on breed (in XLM unit).
//
pub const JERSEY_PRICE: i128 = 1000;
pub const LIMOUSIN_PRICE: i128 = 1000;
pub const HALLIKAR_PRICE: i128 = 1000;
pub const HEREFORD_PRICE: i128 = 5000;
pub const HOLSTEIN_PRICE: i128 = 15000;
pub const SIMMENTAL_PRICE: i128 = 15000;

// Cow feeding stats multiplier, with 2 digit decimal precision.
// For every feeding event, it will give you:
// 0.5% rewards when ON_TIME -- 50 (0.5 x 100)
// 0.25% rewards when LATE -- 25 (0.25 x 100)
// 1% fines when FORGET -- 100 (1 x 100)
// 100% equivalent to 10_000
//
pub const ON_TIME_REWARD: i128 = 50;
pub const LATE_REWARD: i128 = 25;
pub const FORGET_FINE: i128 = 100;
pub const PRECISION_100_PERCENT: i128 = 10_000;

// Cow feeding ledger limit.
//
pub const WELL_FED: u32 = 4320;
pub const ON_TIME_FEED: u32 = 8640;
pub const LATE_FEED: u32 = 12960;
