n_games = 10000000
instance_type = "c8g.medium"

# Path to the binary, relative to the TF root. 
local_binary_path = "../target/aarch64-unknown-linux-musl/release/the-52-game"

# Path where Terraform will write the generated private key (relative to infrastructure/)
generated_private_key_path = "./deploy_key.pem"