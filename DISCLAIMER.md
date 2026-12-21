# Disclaimer & Risk Notice

English | [繁體中文](./DISCLAIMER-TW.md)

## 1. Unofficial Project

This project (`nidin-sdk` / `nidin-mcp`) is an **unofficial**, community-maintained open-source tool. It is **not** affiliated with, endorsed by, or authorized by Nidin (`order.nidin.shop`) or any partner restaurant brands. All trademarks, brand names, and menu data belong to their respective owners.

## 2. Real-World Ordering & Financial Risks

This tool includes write operations that affect real-world orders and account state, including:

- Creating, updating, and deleting shopping carts (`nidin_create_cart`, `nidin_add_cart_product`, `nidin_delete_cart`)
- Submitting real orders (`nidin_submit_order`)
- Cancelling orders (`nidin_cancel_order`)
- Claiming promo codes and transferring points (`nidin_claim_code`, `transfer_points`)
- Updating user profile data (`nidin_update_user_info`)

**Important**:
- Submitting an order through an AI agent / MCP **places a real order at a physical store and creates real financial obligation**.
- Once a store accepts or begins preparing an order, cancellation via API may be rejected and you will need to contact the store directly.
- You are strongly advised to configure **human approval (Require Approval)** in your MCP client for all write/order/cancel/points/profile tools to prevent unintended actions.

## 3. Account Security & Session Storage

- After login, `nidin-mcp` stores a ~30-day JWT session token locally (Unix default: `~/.config/nidin-mcp/session.json` with `0600` permissions; Windows default: `%APPDATA%\nidin-mcp\session.json`).
- Keep this file and your credentials strictly confidential. **Never commit `session.json` to Git or share it with others.**
- If you suspect token leakage, change your password immediately via the official Nidin website or app.

## 4. API Stability & Rate Limits

- This project interacts with undocumented web endpoints that may change or break at any time without notice.
- Do not use this tool for high-frequency scraping, abusive automation, or any activity violating Nidin's Terms of Service, which may result in rate limiting or account suspension.

## 5. Limitation of Liability

This software is provided "AS IS" under the [MIT License](./LICENSE), without warranty of any kind. You assume all risks arising from its use, including but not limited to accidental orders, financial loss, account restrictions, or inaccurate menu/pricing data.
