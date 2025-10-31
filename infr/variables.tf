variable "aws_region" {
  type    = string
  default = "us-east-2"
}

variable "instance_type" {
  type    = string
  default = "t4g.nano"
}

variable "ssh_user" {
  type    = string
  default = "ec2-user"
  description = "Default user for Amazon Linux 2 ARM instances"
}


variable "allowed_ssh_cidr" {
  type    = string
  default = "0.0.0.0/0"
  description = "CIDR range allowed to SSH in. Default open - restrict for production."
}

variable "local_binary_path" {
  type        = string
  description = "Path to the compiled the-52-game binary on the machine running terraform."
  default     = "../target/aarch64-unknown-linux-musl/release/the-52-game"
}

variable "generated_private_key_path" {
  type        = string
  description = "Path where Terraform will write the generated private key for the AWS key pair."
  default     = "./deploy_key.pem"
}

variable "n_games" {
  type        = number
  description = "Number of games to run; passed as CLI argument to the binary on the instance."
  default     = 1000000
}
