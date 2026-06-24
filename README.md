# credit-card-type

[![All Contributors](https://img.shields.io/badge/all_contributors-1-orange.svg?style=flat-square)](#contributors-)

[![crates.io](https://img.shields.io/crates/v/credit-card-type.svg)](https://crates.io/crates/credit-card-type)
[![docs.rs](https://docs.rs/credit-card-type/badge.svg)](https://docs.rs/credit-card-type)
[![CI](https://github.com/trananhtung/credit-card-type/actions/workflows/ci.yml/badge.svg)](https://github.com/trananhtung/credit-card-type/actions/workflows/ci.yml)
[![license](https://img.shields.io/crates/l/credit-card-type.svg)](#license)

**Detect a credit card brand from a full or partial number.**

`credit-card-type` figures out the card brand (Visa, Mastercard, American Express, …) from
a card number — including **partial** numbers, for *type-as-you-go* detection as the user
types. It is **not** a validation library; it is the building block a payment form uses to
show the right brand icon, apply the right spacing, and hint the CVV length.

A faithful Rust port of Braintree's
[`credit-card-type`](https://www.npmjs.com/package/credit-card-type) npm package, which has
no Rust equivalent.

- **Zero dependencies**
- **`#![no_std]`**
- 14 brands: Visa, Mastercard, American Express, Diners Club, Discover, JCB, UnionPay,
  Maestro, Mir, Elo, Hiper, Hipercard, Verve, Naranja
- Differential-tested against the reference `credit-card-type` implementation

## Install

```toml
[dependencies]
credit-card-type = "0.1"
```

## Usage

```rust
use credit_card_type::credit_card_type;

// A long-enough prefix resolves to a single brand.
let cards = credit_card_type("4111111111111111");
assert_eq!(cards.len(), 1);
assert_eq!(cards[0].type_, "visa");
assert_eq!(cards[0].nice_type, "Visa");
assert_eq!(cards[0].gaps, &[4, 8, 12]);       // "4111 1111 1111 1111"
assert_eq!(cards[0].lengths, &[16, 18, 19]);
assert_eq!(cards[0].code.name, "CVV");
assert_eq!(cards[0].code.size, 3);

// A short, ambiguous prefix returns every candidate (good for live UI feedback).
let ambiguous = credit_card_type("6");
assert!(ambiguous.len() > 1); // Discover, UnionPay, Maestro, Elo, Hiper, Hipercard

// An impossible prefix returns nothing; an empty string returns all brands.
assert!(credit_card_type("9999").is_empty());
assert_eq!(credit_card_type("").len(), 14);
```

Look up a brand's metadata directly:

```rust
use credit_card_type::{get_type_info, brand};

let amex = get_type_info(brand::AMERICAN_EXPRESS).unwrap();
assert_eq!(amex.gaps, &[4, 10]);   // "3782 822463 10005"
assert_eq!(amex.lengths, &[15]);
assert_eq!(amex.code.name, "CID");
assert_eq!(amex.code.size, 4);
```

## Returned data

`credit_card_type` returns a `Vec<CardType>`, each with:

| Field            | Meaning                                                                 |
| ---------------- | ----------------------------------------------------------------------- |
| `type_`          | code-friendly id, e.g. `visa`, `american-express`                       |
| `nice_type`      | display name, e.g. `Visa`, `American Express`                           |
| `gaps`           | indices to insert spaces when formatting (e.g. `[4, 8, 12]`)            |
| `lengths`        | valid total digit lengths                                               |
| `code`           | security-code `name` and `size`                                         |
| `match_strength` | `Some(n)` once the input is determinate, used to pick the best match    |

When the input is long enough to identify one brand conclusively, the result has a single
entry; otherwise every still-possible brand is returned in a stable order.

**Normalize first:** strip spaces and separators so the input is digits only.

## Note on scope

This port covers detection (`credit_card_type` and `get_type_info`). The npm package's
runtime customization API (`addCard` / `updateCard` / `removeCard` / `changeOrder`), which
relies on mutable global state, is intentionally omitted.

## Contributors ✨

This project follows the [all-contributors](https://github.com/all-contributors/all-contributors) specification. Contributions of any kind are welcome — code, docs, bug reports, ideas, reviews! See the [emoji key](https://allcontributors.org/docs/en/emoji-key) for how each contribution is recognized, and open a PR or issue to get involved.

Thanks goes to these wonderful people:

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- prettier-ignore-start -->
<!-- markdownlint-disable -->
<table>
  <tbody>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://github.com/trananhtung"><img src="https://avatars.githubusercontent.com/u/30992229?v=4?s=100" width="100px;" alt="Tung Tran"/><br /><sub><b>Tung Tran</b></sub></a><br /><a href="https://github.com/trananhtung/./commits?author=trananhtung" title="Code">💻</a> <a href="#maintenance-trananhtung" title="Maintenance">🚧</a></td>
    </tr>
  </tbody>
</table>

<!-- markdownlint-restore -->
<!-- prettier-ignore-end -->

<!-- ALL-CONTRIBUTORS-LIST:END -->

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.
