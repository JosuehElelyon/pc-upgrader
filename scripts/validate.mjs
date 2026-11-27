import { execSync } from 'node:child_process'

const run = (cmd) => {
  console.log(`\n▶ ${cmd}`)
  execSync(cmd, { stdio: 'inherit' })
}

run('cargo test --manifest-path crates/hardware-core/Cargo.toml')
run('npm run build:web')
console.log('\n✓ Validação concluída com sucesso!')
