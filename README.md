# PC Upgrader

Scanner visual de hardware e guia inteligente de upgrades para Windows — construído com **Tauri 2 + Rust + Vue 3 + TypeScript**.

## Download (Windows 10 / 11 — 64 bits)

- **Download direto da última versão:** [Baixar PC-Upgrader-Setup-x64.exe](https://github.com/JosuehElelyon/pc-upgrader/releases/latest/download/PC-Upgrader-Setup-x64.exe)
- **Todas as versões:** [Ver Releases no GitHub](https://github.com/JosuehElelyon/pc-upgrader/releases)

## Funcionalidades

- **Animação Raio-X em Tempo Real**: escaneia Placa-Mãe, CPU, Memória RAM, GPU e Armazenamento via CIM/WMI + `sysinfo`.
- **Mapa de Peças Físicas**: identifica modelo exato, Part Number da RAM, slots ocupados vs livres (Dual Channel vs Single Channel) e peças expansíveis, trocáveis ou soldadas (notebook).
- **Recomendações Inteligentes**:
  - **Adicionar Peça**: sugere exatamente mais 1 pente de RAM compatível ou SSD extra sem desperdiçar o que você já tem.
  - **Trocar por Melhor**: sugere upgrades compatíveis com seu socket, geração DDR e barramento.
- **Busca de Preços na Internet**: busca ofertas ao vivo (Mercado Livre) + links filtrados para KaBuM!, Pichau, Terabyte e Amazon BR.
- **Guia Passo a Passo Interativo**: explica como trocar/instalar cada peça com checklist clicável, ferramentas e cuidados de segurança.
- **Consultor IA Opcional**: suporte a Gemini e OpenAI com chave salva no cofre nativo do Windows (`keyring`).

## Desenvolvimento Local

```bash
npm install
npm run dev
```

## Validação & Nova Release

```bash
npm run validate
npm run release 1.0.1
```
