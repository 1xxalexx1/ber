# ber.

simple rust based tui for ai inference
not trying to be the next claude code or opencode

## current features
- chat with any model from openrouter
- interactive model selector
- show basic model info

## setup
- requires the rust toolchain (cargo) installed
- clone the repo:
  - ```git clone git@github.com:1xxalexx1/ber.git``` (ssh)
  - ```git clone https://github.com/1xxalexx1/ber.git``` (https)
  - ```gh repo clone 1xxalexx1/ber``` (gh cli)
- run the single rust file
  - ```cd ber && cargo run```
- set your api key in the config:
  - ```mkdir -p ~/.config/ber && [INSERT TEXT EDITOR HERE] ~/.config/ber/config.toml```
  - paste this in, filled with your own values:
    ```toml
    model = "mistralai/mistral-nemo"
    api_key = "sk-or-..."
    ```

## notes
- the tui will look frozen when you punch in a prompt - thats just how it works for now - streamed responses are on the way, dont be alarmed
- error messages may be vague - thats me being lazy
- for now this app has only been tested on macOS, it will likely work on linux due to the similarities between them but i do not guarantee it
- it is extremely basic right now, thats the point, no noise, just talk to the ai, test it, be done
- it should be possible to change the provider by just changing the get and post requests tho this is unsupported and untested

## future
- from scratch agent built in rust
- comparison tool for different providers
- more providers
- ui/ux improvements
- vim-style controls
- a non tui frontend (gpui mayhaps?)
- an ios app
