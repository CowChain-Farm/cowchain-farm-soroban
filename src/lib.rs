#![no_std]

use soroban_sdk::{contract, contractimpl, token, Address, BytesN, Env, String, Symbol, Vec};

use crate::constants::*;
use crate::enums::*;
use crate::interface::*;
use crate::types::*;

mod constants;
mod enums;
mod interface;
mod types;

#[contract]
pub struct CowContract;

#[contractimpl]
impl CowContractTrait for CowContract {
    fn init(env: Env, admin: Address, native_token: Address, message: String) -> Status {
        // The init password only guards first-time initialization. Replace INIT_PASSWORD
        // before deploying, or use a deployer contract to control initialization.
        let internal_password = String::from_str(&env, INIT_PASSWORD);
        if message.ne(&internal_password) {
            return Status::TryAgain;
        }
        // check admin key in storage.
        let is_admin_exist = env.storage().instance().has(&DataKey::Admin);
        if is_admin_exist {
            // if admin key exist, means that contract has been initialized.
            return Status::AlreadyInitialized;
        }
        // check admin authorization
        admin.require_auth();
        // save admin, native token, and record current initialization Ledger.
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::NativeToken, &native_token);
        env.storage()
            .instance()
            .set(&DataKey::InitializedLedger, &env.ledger().sequence());
        // bump storage instance lifetime to 1 month
        env.storage()
            .instance()
            .extend_ttl(LEDGER_AMOUNT_IN_1_MONTH, LEDGER_AMOUNT_IN_1_MONTH);
        Status::Ok
    }

    fn upgrade(env: Env, new_wasm_hash: BytesN<32>) -> Status {
        // check Admin key in storage.
        // if Admin key not exist, contract has not been initialized.
        let is_admin_exist = env.storage().instance().has(&DataKey::Admin);
        if !is_admin_exist {
            return Status::NotInitialized;
        }

        // load the Admin address and get its authorization.
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        // update the Cowchain Farm contract.
        env.deployer().update_current_contract_wasm(new_wasm_hash);
        Status::Upgraded
    }

    fn bump_instance(env: Env, ledger_amount: u32) -> Status {
        // check Admin key in storage.
        // if Admin key not exist, contract has not been initialized.
        let is_admin_exist = env.storage().instance().has(&DataKey::Admin);
        if !is_admin_exist {
            return Status::NotInitialized;
        }

        // load the Admin address and get its authorization.
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        // bump instance storage
        env.storage()
            .instance()
            .extend_ttl(ledger_amount, ledger_amount);
        Status::Bumped
    }

    fn health_check(env: Env) -> CowStatus {
        CowStatus {
            status: Status::Ok,
            ledger: env.ledger().sequence(),
        }
    }

    fn open_donation(env: Env, from: Address, amount: i128) -> Status {
        // check Admin key in storage.
        // if Admin key not exist, contract has not been initialized.
        let is_admin_exist = env.storage().instance().has(&DataKey::Admin);
        if !is_admin_exist {
            return Status::Fail;
        }

        // if Native Token key not exist, contract has not been initialized.
        let is_native_token_exist = env.storage().instance().has(&DataKey::NativeToken);
        if !is_native_token_exist {
            return Status::Fail;
        }

        from.require_auth();

        // initiate native token client.
        let native_token: Address = env.storage().instance().get(&DataKey::NativeToken).unwrap();
        let native_token_client = token::Client::new(&env, &native_token);

        if amount <= 0 {
            return Status::Fail;
        }

        // transfer native token from user to contract, rejecting amounts that overflow stroops.
        let donation_amount = match amount.checked_mul(STROOPS_PER_XLM) {
            Some(value) => value,
            None => return Status::Fail,
        };
        native_token_client.transfer(&from, &env.current_contract_address(), &donation_amount);

        Status::Ok
    }

    fn buy_cow(
        env: Env,
        user: Address,
        cow_name: Symbol,
        cow_id: String,
        cow_breed: CowBreed,
    ) -> BuyCowResult {
        // ensures that user has authorized invocation of this contract.
        user.require_auth();

        // if Native Token key not exist, contract has not been initialized.
        let is_native_token_exist = env.storage().instance().has(&DataKey::NativeToken);
        if !is_native_token_exist {
            return BuyCowResult::default(env, Status::NotInitialized);
        }

        // initiate native token client.
        let native_token: Address = env.storage().instance().get(&DataKey::NativeToken).unwrap();
        let native_token_client = token::Client::new(&env, &native_token);

        // get user balance.
        let user_native_token_balance: i128 = native_token_client.balance(&user);

        // The user must keep the network reserve plus a small buffer after paying for a cow.
        let minimum_user_balance: i128 = MINIMUM_USER_BALANCE_STROOPS;

        // get cow price based on their breed (the price will be in stroops unit).
        let cow_price_in_stroops: i128 = get_cow_base_price_in_stroops(&cow_breed);

        // cancel the transaction unless the user keeps more than the reserve after payment.
        if affordable_balance_after_purchase(
            user_native_token_balance,
            cow_price_in_stroops,
            minimum_user_balance,
        )
        .unwrap_or(i128::MIN)
            <= 0
        {
            return BuyCowResult::default(env, Status::InsufficientFund);
        }

        // transfer native token to supplier to complete the buying process.
        native_token_client.transfer(
            &user,
            &env.current_contract_address(),
            &cow_price_in_stroops,
        );

        // new cow data.
        let new_cow_data = CowData {
            id: cow_id.clone(),
            name: cow_name,
            breed: cow_breed,
            born_ledger: env.ledger().sequence(),
            last_fed_ledger: env.ledger().sequence(),
            feeding_stats: CowFeedingStats::default(),
        };
        let mut cow_ownership_list: Vec<String> = Vec::new(&env);

        // if ownership data exist, append the data to ownership list.
        let is_owner_exist = env.storage().persistent().has(&user);
        if is_owner_exist {
            // get current ownership data.
            let ownership_data: Vec<String> = env.storage().persistent().get(&user).unwrap();
            cow_ownership_list.append(&ownership_data);
        }

        // save ownership data & bump lifetime to 1 week.
        cow_ownership_list.push_back(cow_id.clone());
        env.storage().persistent().set(&user, &cow_ownership_list);
        env.storage().persistent().extend_ttl(
            &user,
            LEDGER_AMOUNT_IN_1_WEEK,
            LEDGER_AMOUNT_IN_1_WEEK,
        );

        // save cow data & bump lifetime to 24 hours.
        env.storage().temporary().set(&cow_id, &new_cow_data);
        env.storage().temporary().extend_ttl(
            &cow_id,
            LEDGER_AMOUNT_IN_24_HOURS,
            LEDGER_AMOUNT_IN_24_HOURS,
        );

        BuyCowResult {
            status: Status::Ok,
            cow_data: new_cow_data,
            ownership: cow_ownership_list,
        }
    }

    fn sell_cow(env: Env, user: Address, cow_id: String) -> SellCowResult {
        // ensures that user has authorized invocation of this contract.
        user.require_auth();

        // if Native Token key not exist, contract has not been initialized.
        let is_native_token_exist = env.storage().instance().has(&DataKey::NativeToken);
        if !is_native_token_exist {
            return SellCowResult::default(env, Status::NotInitialized);
        }

        // check if cow still alive.
        let is_cow_alive = env.storage().temporary().has(&cow_id);
        if !is_cow_alive {
            return SellCowResult::default(env, Status::NotFound);
        }

        // check if ownership data exist.
        let is_ownership_exist = env.storage().persistent().has(&user);
        if !is_ownership_exist {
            return SellCowResult::default(env, Status::MissingOwnership);
        }

        // get cow data.
        let cow_data: CowData = env.storage().temporary().get(&cow_id).unwrap();

        // here we check the age of the cow.
        // a cow can only be sold after it has been alive for 3 days.
        let current_ledger: u32 = env.ledger().sequence();
        let cow_age: u32 = current_ledger - cow_data.born_ledger;
        if cow_age < LEDGER_AMOUNT_IN_3_DAYS {
            return SellCowResult::default(env, Status::Underage);
        }

        // calculate cow selling price.
        let cow_base_price: i128 = get_cow_base_price_in_stroops(&cow_data.breed);
        let cow_selling_price = get_cow_appraisal_price(&cow_data, cow_base_price);

        // initiate native token client.
        let native_token: Address = env.storage().instance().get(&DataKey::NativeToken).unwrap();
        let native_token_client = token::Client::new(&env, &native_token);

        // get current contract balance.
        let contract_native_token_balance: i128 =
            native_token_client.balance(&env.current_contract_address());
        if contract_native_token_balance < cow_selling_price {
            return SellCowResult::default(env, Status::InsufficientFund);
        }

        // transfer native token to user to complete the selling process.
        native_token_client.transfer(&env.current_contract_address(), &user, &cow_selling_price);

        // get ownership list and remove Cow ID.
        let mut cow_ownership_list: Vec<String> = env.storage().persistent().get(&user).unwrap();
        let index = match cow_ownership_list.first_index_of(&cow_id) {
            Some(index) => index,
            // The cow record exists but is not listed under this owner, so refuse the sale
            // instead of panicking on a missing index.
            None => return SellCowResult::default(env, Status::MissingOwnership),
        };
        cow_ownership_list.remove_unchecked(index);

        // save new ownership data & bump lifetime to 1 week.
        env.storage().persistent().set(&user, &cow_ownership_list);
        env.storage().persistent().extend_ttl(
            &user,
            LEDGER_AMOUNT_IN_1_WEEK,
            LEDGER_AMOUNT_IN_1_WEEK,
        );

        // remove cow data from storage.
        env.storage().temporary().remove(&cow_id);

        SellCowResult {
            status: Status::Ok,
            ownership: cow_ownership_list,
        }
    }

    fn cow_appraisal(env: Env, cow_id: String) -> CowAppraisalResult {
        // check if cow still alive.
        let is_cow_alive = env.storage().temporary().has(&cow_id);
        if !is_cow_alive {
            return CowAppraisalResult::default(Status::NotFound);
        }

        // get cow price based on their breed (the price will be in XLM unit).
        let cow_data: CowData = env.storage().temporary().get(&cow_id).unwrap();
        let cow_base_price: i128 = get_cow_base_price_in_stroops(&cow_data.breed);

        // get cow appraisal price.
        let cow_price_appraisal = get_cow_appraisal_price(&cow_data, cow_base_price);

        CowAppraisalResult {
            status: Status::Ok,
            price: cow_price_appraisal,
        }
    }

    fn feed_the_cow(env: Env, user: Address, cow_id: String) -> CowStatus {
        // check if cow still alive.
        let is_cow_alive = env.storage().temporary().has(&cow_id);
        if !is_cow_alive {
            return CowStatus::new(env, Status::NotFound);
        }

        // check if ownership data exist.
        let is_ownership_exist = env.storage().persistent().has(&user);
        if !is_ownership_exist {
            return CowStatus::new(env, Status::MissingOwnership);
        }

        // get cow data from storage.
        let mut cow_data: CowData = env.storage().temporary().get(&cow_id).unwrap();

        // so in 24 hours there are approximately 17280 ledger.
        // we have 4 feeding time zone, that is every 4320 ledger.
        //
        // the time zones are:
        // 1st 4320 ledger -> FULL
        // 2nd 4320 ledger -> ON TIME
        // 3rd 4320 ledger -> LATE
        // 4th 4320 ledger -> FORGET
        //
        // the basic rule in Cowchain Farm are:
        // if feed distance are less than 4320 ledger, the cow won't eat, still full.
        // if feed distance are more than 17280 ledger, the cow will die.

        // find out feeding distance.
        let current_ledger: u32 = env.ledger().sequence();
        let last_fed_ledger: u32 = cow_data.last_fed_ledger;
        let feed_distance: u32 = current_ledger - last_fed_ledger;

        // when the cow is still full, no bump operation will be made to its data.
        if feed_distance <= WELL_FED {
            return CowStatus::new(env, Status::FullStomach);
        }

        // calculate feeding stats.
        let mut on_time = cow_data.feeding_stats.on_time;
        let mut late = cow_data.feeding_stats.late;
        let mut forget = cow_data.feeding_stats.forget;

        if feed_distance > WELL_FED && feed_distance <= ON_TIME_FEED {
            on_time = on_time + 1;
        }
        if feed_distance > ON_TIME_FEED && feed_distance <= LATE_FEED {
            late = late + 1;
        }
        if feed_distance > LATE_FEED {
            forget = forget + 1;
        }

        // update cow data.
        cow_data.last_fed_ledger = env.ledger().sequence();
        cow_data.feeding_stats = CowFeedingStats {
            on_time,
            late,
            forget,
        };

        // save updated cow data & bump lifetime to 24 hours.
        env.storage().temporary().set(&cow_id, &cow_data);
        env.storage().temporary().extend_ttl(
            &cow_id,
            LEDGER_AMOUNT_IN_24_HOURS,
            LEDGER_AMOUNT_IN_24_HOURS,
        );

        // bump user lifetime to 1 week.
        env.storage().persistent().extend_ttl(
            &user,
            LEDGER_AMOUNT_IN_1_WEEK,
            LEDGER_AMOUNT_IN_1_WEEK,
        );

        CowStatus {
            status: Status::Ok,
            ledger: cow_data.last_fed_ledger,
        }
    }

    fn get_all_cow(env: Env, user: Address) -> GetAllCowResult {
        // ensures that user has authorized invocation of this contract.
        user.require_auth();

        // check if ownership data exist.
        let is_ownership_exist = env.storage().persistent().has(&user);
        if !is_ownership_exist {
            return GetAllCowResult {
                status: Status::Fail,
                data: Vec::new(&env),
            };
        }

        // get ownership data.
        let ownership_data: Vec<String> = env.storage().persistent().get(&user).unwrap();

        // get all cow data.
        let mut cow_data_list: Vec<CowData> = Vec::new(&env);
        for cow_id in ownership_data {
            let is_cow_alive = env.storage().temporary().has(&cow_id);
            if !is_cow_alive {
                continue;
            }
            let cow_data: CowData = env.storage().temporary().get(&cow_id).unwrap();
            cow_data_list.push_back(cow_data);
        }

        GetAllCowResult {
            status: Status::Ok,
            data: cow_data_list,
        }
    }
}

fn affordable_balance_after_purchase(balance: i128, price: i128, minimum: i128) -> Option<i128> {
    balance.checked_sub(minimum)?.checked_sub(price)
}

fn get_cow_base_price_in_stroops(breed: &CowBreed) -> i128 {
    // get cow price based on their breed (the price will be in XLM unit).
    let cow_price_in_native_token = match breed {
        CowBreed::Jersey => JERSEY_PRICE,
        CowBreed::Limousin => LIMOUSIN_PRICE,
        CowBreed::Hallikar => HALLIKAR_PRICE,
        CowBreed::Hereford => HEREFORD_PRICE,
        CowBreed::Holstein => HOLSTEIN_PRICE,
        CowBreed::Simmental => SIMMENTAL_PRICE,
    };

    // Soroban operates on stroops, the smallest unit of the native token.
    cow_price_in_native_token * STROOPS_PER_XLM
}

fn get_cow_appraisal_price(cow_data: &CowData, cow_base_price: i128) -> i128 {
    // calculate appraisal multiplier.
    let on_time_rewards: i128 = (cow_data.feeding_stats.on_time as i128) * ON_TIME_REWARD;
    let late_rewards: i128 = (cow_data.feeding_stats.late as i128) * LATE_REWARD;
    let forget_fines: i128 = (cow_data.feeding_stats.forget as i128) * FORGET_FINE;
    let mut rewards_fines_multiplier: i128 = on_time_rewards + late_rewards - forget_fines;
    if rewards_fines_multiplier < -PRECISION_100_PERCENT {
        // rewards_or_fines cannot less than 0.
        rewards_fines_multiplier = -PRECISION_100_PERCENT;
    }
    let rewards_or_fines: i128 =
        (cow_base_price * rewards_fines_multiplier) / PRECISION_100_PERCENT;

    // calculate cow appraisal price.
    cow_base_price + rewards_or_fines
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::symbol_short;

    fn cow_with_stats(breed: CowBreed, feeding_stats: CowFeedingStats) -> CowData {
        let env = Env::default();
        CowData {
            id: String::from_str(&env, "cow-1"),
            name: symbol_short!("daisy"),
            breed,
            born_ledger: 0,
            last_fed_ledger: 0,
            feeding_stats,
        }
    }

    #[test]
    fn breed_prices_are_converted_to_stroops() {
        assert_eq!(
            get_cow_base_price_in_stroops(&CowBreed::Jersey),
            10_000_000_000
        );
        assert_eq!(
            get_cow_base_price_in_stroops(&CowBreed::Hereford),
            50_000_000_000
        );
        assert_eq!(
            get_cow_base_price_in_stroops(&CowBreed::Holstein),
            150_000_000_000
        );
    }

    #[test]
    fn on_time_feeding_increases_appraisal() {
        let base = get_cow_base_price_in_stroops(&CowBreed::Jersey);
        let cow = cow_with_stats(
            CowBreed::Jersey,
            CowFeedingStats {
                on_time: 1,
                late: 0,
                forget: 0,
            },
        );

        assert_eq!(
            get_cow_appraisal_price(&cow, base),
            base + (base * ON_TIME_REWARD) / PRECISION_100_PERCENT
        );
    }

    #[test]
    fn forget_fines_are_clamped_to_the_base_price() {
        let base = get_cow_base_price_in_stroops(&CowBreed::Jersey);
        let fully_fined = cow_with_stats(
            CowBreed::Jersey,
            CowFeedingStats {
                on_time: 0,
                late: 0,
                forget: 100,
            },
        );
        let over_fined = cow_with_stats(
            CowBreed::Jersey,
            CowFeedingStats {
                on_time: 0,
                late: 0,
                forget: 200,
            },
        );

        assert_eq!(get_cow_appraisal_price(&fully_fined, base), 0);
        assert_eq!(get_cow_appraisal_price(&over_fined, base), 0);
    }

    #[test]
    fn purchase_requires_funds_above_the_reserve() {
        let price = get_cow_base_price_in_stroops(&CowBreed::Jersey);

        assert_eq!(
            affordable_balance_after_purchase(
                price + MINIMUM_USER_BALANCE_STROOPS + 1,
                price,
                MINIMUM_USER_BALANCE_STROOPS,
            ),
            Some(1)
        );
        assert_eq!(
            affordable_balance_after_purchase(
                price + MINIMUM_USER_BALANCE_STROOPS,
                price,
                MINIMUM_USER_BALANCE_STROOPS,
            ),
            Some(0)
        );
    }

    #[test]
    fn purchase_reports_negative_balances_and_underflow() {
        let price = get_cow_base_price_in_stroops(&CowBreed::Holstein);

        // A shortfall is reported as a negative balance and rejected by the caller.
        assert_eq!(
            affordable_balance_after_purchase(price - 1, price, 0),
            Some(-1)
        );
        // Arithmetic that would wrap returns None instead of a bogus balance.
        assert_eq!(affordable_balance_after_purchase(i128::MIN, price, 0), None);
        assert_eq!(
            affordable_balance_after_purchase(i128::MIN, price, MINIMUM_USER_BALANCE_STROOPS),
            None
        );
    }

    #[test]
    fn late_feeding_adds_a_smaller_reward() {
        let base = get_cow_base_price_in_stroops(&CowBreed::Limousin);
        let cow = cow_with_stats(
            CowBreed::Limousin,
            CowFeedingStats {
                on_time: 0,
                late: 1,
                forget: 0,
            },
        );

        assert_eq!(
            get_cow_appraisal_price(&cow, base),
            base + (base * LATE_REWARD) / PRECISION_100_PERCENT
        );
    }

    #[test]
    fn combined_feeding_stats_are_summed() {
        let base = get_cow_base_price_in_stroops(&CowBreed::Hereford);
        let cow = cow_with_stats(
            CowBreed::Hereford,
            CowFeedingStats {
                on_time: 2,
                late: 1,
                forget: 1,
            },
        );
        let multiplier = (2 * ON_TIME_REWARD) + LATE_REWARD - FORGET_FINE;

        assert_eq!(
            get_cow_appraisal_price(&cow, base),
            base + (base * multiplier) / PRECISION_100_PERCENT
        );
    }

    #[test]
    fn zero_feeding_stats_return_the_base_price() {
        let base = get_cow_base_price_in_stroops(&CowBreed::Simmental);
        let cow = cow_with_stats(CowBreed::Simmental, CowFeedingStats::default());

        assert_eq!(get_cow_appraisal_price(&cow, base), base);
    }

    #[test]
    fn every_breed_price_matches_its_constant() {
        let breeds = [
            (CowBreed::Jersey, JERSEY_PRICE),
            (CowBreed::Limousin, LIMOUSIN_PRICE),
            (CowBreed::Hallikar, HALLIKAR_PRICE),
            (CowBreed::Hereford, HEREFORD_PRICE),
            (CowBreed::Holstein, HOLSTEIN_PRICE),
            (CowBreed::Simmental, SIMMENTAL_PRICE),
        ];

        for (breed, price) in breeds {
            assert_eq!(
                get_cow_base_price_in_stroops(&breed),
                price * STROOPS_PER_XLM
            );
        }
    }
}
