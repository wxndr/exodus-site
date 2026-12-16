# Exodus PvE site

Static site for the Exodus PvE Arma Reforger community server (server info, rules, monetization plan for the Bohemia Interactive monetization application).

Pages are generated in Rust (Maud templates, `src/main.rs`) and styled with Tailwind CSS v4 (`style/input.css`).

- `npm install` once
- `npm run build` generates `dist/` (HTML via cargo, CSS via Tailwind)
- `npm run deploy` builds and deploys to Cloudflare
- Put `logo.png` in `static/` and screenshots in `static/community/`; they are copied to `dist/assets/`
