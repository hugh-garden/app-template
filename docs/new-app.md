# Starting a new app

`scripts/new-app.sh` deletes this file once it has run.

1. Copy the template without its build output, then start a repository:

   ```sh
   cp -r app-template my-app && cd my-app
   rm -rf target .git
   git init
   ```

2. Rename it. The slug is the binary and package name. The product name is what users see. The identifier is the reverse-DNS app ID and decides where data is stored, so pick it once and keep it.

   ```sh
   scripts/new-app.sh my-app "My App" dev.myapp.app
   ```

   This rewrites every mention of the template's names: the crate names in every `Cargo.toml` and `use` path, `APP_NAME` in `app/src/main.rs`, the data directory in `crates/core/src/service.rs`, and `scripts/app.env`.

3. Replace `assets/icon.svg` and run `scripts/icons.sh` to render the app icons. It needs ImageMagick.

4. Run `scripts/check.sh` and commit.

5. Swap the example feature for your own. [architecture.md](architecture.md#replacing-the-example) lists the files involved.
