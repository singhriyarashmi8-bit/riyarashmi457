#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, String, Vec};

#[contracttype]
#[derive(Clone)]
pub struct Credential {
    pub student_address: Address,
    pub institution: String,
    pub course_name: String,
    pub issue_date: u64,
    pub credential_hash: String,
    pub is_revoked: bool,
}

#[contracttype]
pub enum DataKey {
    Credential(u64),
    CredentialCount,
    Admin,
}

#[contract]
pub struct EducationCredentials;

#[contractimpl]
impl EducationCredentials {
    /// Initialize the contract with an admin address
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Contract already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::CredentialCount, &0u64);
    }

    /// Issue a new credential
    pub fn issue_credential(
        env: Env,
        admin: Address,
        student_address: Address,
        institution: String,
        course_name: String,
        credential_hash: String,
    ) -> u64 {
        // Verify admin
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        if admin != stored_admin {
            panic!("Only admin can issue credentials");
        }

        // Get and increment credential count
        let mut count: u64 = env.storage().instance().get(&DataKey::CredentialCount).unwrap();
        let credential_id = count;
        count += 1;
        env.storage().instance().set(&DataKey::CredentialCount, &count);

        // Create credential
        let credential = Credential {
            student_address: student_address.clone(),
            institution,
            course_name,
            issue_date: env.ledger().timestamp(),
            credential_hash,
            is_revoked: false,
        };

        // Store credential
        env.storage().persistent().set(&DataKey::Credential(credential_id), &credential);

        // Emit event
        env.events().publish(
            (symbol_short!("issued"), student_address),
            credential_id,
        );

        credential_id
    }

    /// Verify a credential
    pub fn verify_credential(env: Env, credential_id: u64) -> Credential {
        env.storage()
            .persistent()
            .get(&DataKey::Credential(credential_id))
            .unwrap_or_else(|| panic!("Credential not found"))
    }

    /// Revoke a credential
    pub fn revoke_credential(env: Env, admin: Address, credential_id: u64) {
        // Verify admin
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        if admin != stored_admin {
            panic!("Only admin can revoke credentials");
        }

        // Get and update credential
        let mut credential: Credential = env
            .storage()
            .persistent()
            .get(&DataKey::Credential(credential_id))
            .unwrap_or_else(|| panic!("Credential not found"));

        credential.is_revoked = true;
        env.storage().persistent().set(&DataKey::Credential(credential_id), &credential);

        // Emit event
        env.events().publish(
            (symbol_short!("revoked"), credential.student_address),
            credential_id,
        );
    }

    /// Get all credentials for a student
    pub fn get_student_credentials(env: Env, student: Address) -> Vec<u64> {
        let count: u64 = env.storage().instance().get(&DataKey::CredentialCount).unwrap_or(0);
        let mut result = Vec::new(&env);

        for i in 0..count {
            if let Some(credential) = env.storage().persistent().get::<DataKey, Credential>(&DataKey::Credential(i)) {
                if credential.student_address == student {
                    result.push_back(i);
                }
            }
        }

        result
    }

    /// Get total credential count
    pub fn get_credential_count(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::CredentialCount).unwrap_or(0)
    }
}