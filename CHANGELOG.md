# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0]

### Added

- Initial release: `credit_card_type` and `get_type_info` plus the `CardType`/`Code`
  types and `brand` constants — a faithful, zero-dependency, `no_std` port of Braintree's
  `credit-card-type` npm package (detection only).
- Type-as-you-go detection across 14 card brands with `gaps`, `lengths`, `code`, and
  `match_strength` metadata.
