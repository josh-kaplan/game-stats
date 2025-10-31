output "instance_public_ip" {
  value       = aws_instance.game.public_ip
  description = "Public IP of the EC2 instance"
}

output "ssh_key_name" {
  value       = aws_key_pair.deployer.key_name
  description = "Name of the AWS key pair created"
}

output "game_output_path" {
  value       = "/home/${var.ssh_user}/game-output.txt"
  description = "Path on the instance where the game output is written"
}
