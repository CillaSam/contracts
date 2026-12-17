//! Derive macros for MergeFi common traits.
//!
//! This crate provides procedural macros that automatically implement
//! storage key traits from `mergefi-common` based on `DataKey` enum variant names.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput};

/// Derives `AdminKey`, `OracleKey`, `TreasuryKey`, and `FeeBpsKey` trait implementations
/// for a `DataKey` enum by matching variant names against the trait key names.
///
/// # Example
///
/// ```ignore
/// #[derive(MergefiKeys)]
/// pub enum DataKey {
///     Admin,
///     Oracle,
///     Treasury,
///     FeeBps,
///     // ... other variants
/// }
/// ```
///
/// This will generate:
/// - `impl AdminKey for DataKey` returning `DataKey::Admin`
/// - `impl OracleKey for DataKey` returning `DataKey::Oracle`
/// - `impl TreasuryKey for DataKey` returning `DataKey::Treasury`
/// - `impl FeeBpsKey for DataKey` returning `DataKey::FeeBps`
///
/// Only the traits for which matching variants exist will be implemented.
/// The macro looks for exact matches: `Admin`, `Oracle`, `Treasury`, and `FeeBps`.
#[proc_macro_derive(MergefiKeys)]
pub fn derive_mergefi_keys(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let data_enum = match &input.data {
        Data::Enum(data_enum) => data_enum,
        _ => {
            return syn::Error::new_spanned(
                &input,
                "MergefiKeys can only be derived for enums",
            )
            .to_compile_error()
            .into();
        }
    };

    // Check which variants exist
    let mut has_admin = false;
    let mut has_oracle = false;
    let mut has_treasury = false;
    let mut has_fee_bps = false;

    for variant in &data_enum.variants {
        let variant_name = variant.ident.to_string();
        match variant_name.as_str() {
            "Admin" => has_admin = true,
            "Oracle" => has_oracle = true,
            "Treasury" => has_treasury = true,
            "FeeBps" => has_fee_bps = true,
            _ => {}
        }
    }

    // Generate implementations only for variants that exist
    let admin_impl = if has_admin {
        quote! {
            impl mergefi_common::AdminKey for #name {
                fn admin_key() -> Self {
                    #name::Admin
                }
            }
        }
    } else {
        quote! {}
    };

    let oracle_impl = if has_oracle {
        quote! {
            impl mergefi_common::OracleKey for #name {
                fn oracle_key() -> Self {
                    #name::Oracle
                }
            }
        }
    } else {
        quote! {}
    };

    let treasury_impl = if has_treasury {
        quote! {
            impl mergefi_common::TreasuryKey for #name {
                fn treasury_key() -> Self {
                    #name::Treasury
                }
            }
        }
    } else {
        quote! {}
    };

    let fee_bps_impl = if has_fee_bps {
        quote! {
            impl mergefi_common::FeeBpsKey for #name {
                fn fee_bps_key() -> Self {
                    #name::FeeBps
                }
            }
        }
    } else {
        quote! {}
    };

    let expanded = quote! {
        #admin_impl
        #oracle_impl
        #treasury_impl
        #fee_bps_impl
    };

    TokenStream::from(expanded)
}
