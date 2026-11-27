use crate::domain::{FormFactor, InstallGuide, InstallStep};

pub fn ram_guide(form_factor: &FormFactor, is_add_only: bool) -> InstallGuide {
    match form_factor {
        FormFactor::Desktop => InstallGuide {
            title: if is_add_only {
                "Como adicionar mais um pente de RAM (Desktop)".to_string()
            } else {
                "Como trocar os módulos de memória RAM (Desktop)".to_string()
            },
            difficulty: "Fácil".to_string(),
            estimated_time: "10 a 15 minutos".to_string(),
            tools_needed: vec![
                "Chave Philips (para abrir a tampa lateral)".to_string(),
                "Superfície limpa e sem estática".to_string(),
            ],
            safety_warnings: vec![
                "Desligue o PC pelo Windows, coloque a chave da fonte em OFF (0) e retire o cabo da tomada.".to_string(),
                "Segure o botão Power por 5 segundos com o PC fora da tomada para descarregar capacitores.".to_string(),
                "Toque em uma parte metálica do gabinete antes de pegar nos pentes para evitar eletricidade estática.".to_string(),
                "Nunca force o pente: alinhe o recorte central do conector com o ressalto do slot.".to_string(),
            ],
            steps: vec![
                InstallStep {
                    number: 1,
                    title: "Abra a tampa lateral esquerda do gabinete".to_string(),
                    detail: "Remova os parafusos traseiros da tampa lateral e deslize-a para trás para expor a placa-mãe.".to_string(),
                },
                InstallStep {
                    number: 2,
                    title: "Localize os slots DIMM e verifique o Dual Channel".to_string(),
                    detail: "Se sua placa tem 4 slots, prefira ocupar A2 e B2 (2º e 4º slots contando a partir do processador) para ativar Dual Channel.".to_string(),
                },
                InstallStep {
                    number: 3,
                    title: "Destrave as presilhas laterais do slot".to_string(),
                    detail: "Empurre suavemente as travas plásticas nas extremidades do slot escolhido até abrirem.".to_string(),
                },
                InstallStep {
                    number: 4,
                    title: "Encaixe o pente até ouvir o clique".to_string(),
                    detail: "Alinhe o chanfro do pente com o slot e pressione igualmente nas duas pontas até a trava fechar sozinha com um clique firme.".to_string(),
                },
                InstallStep {
                    number: 5,
                    title: "Ligue o PC e ative XMP / EXPO na BIOS".to_string(),
                    detail: "Ao ligar, pressione DEL ou F2 para entrar na BIOS e habilite o perfil XMP (Intel) ou DOCP/EXPO (AMD) para rodar na frequência máxima.".to_string(),
                },
            ],
        },
        FormFactor::Notebook => InstallGuide {
            title: if is_add_only {
                "Como adicionar mais um pente SO-DIMM (Notebook)".to_string()
            } else {
                "Como trocar a memória RAM SO-DIMM (Notebook)".to_string()
            },
            difficulty: "Moderada".to_string(),
            estimated_time: "15 a 25 minutos".to_string(),
            tools_needed: vec![
                "Chave Philips de precisão (PH0 ou PH1)".to_string(),
                "Espátula plástica ou cartão rígido para destravar a tampa".to_string(),
            ],
            safety_warnings: vec![
                "Desligue completamente o notebook e desconecte o carregador.".to_string(),
                "Após abrir a tampa inferior, desconecte o cabo da bateria interna antes de tocar na placa.".to_string(),
                "Confirme que o módulo comprado é SO-DIMM (curto para notebook) e da mesma geração DDR.".to_string(),
            ],
            steps: vec![
                InstallStep {
                    number: 1,
                    title: "Remova os parafusos da tampa inferior".to_string(),
                    detail: "Coloque o notebook virado para baixo sobre um pano macio e organize os parafusos por tamanho.".to_string(),
                },
                InstallStep {
                    number: 2,
                    title: "Destrave a carcaça com espátula plástica".to_string(),
                    detail: "Passe a espátula nas bordas com cuidado até soltar as travas plásticas sem arranhar.".to_string(),
                },
                InstallStep {
                    number: 3,
                    title: "Desconecte o conector da bateria".to_string(),
                    detail: "Solte o cabo da bateria da placa-mãe para eliminar qualquer corrente elétrica residual.".to_string(),
                },
                InstallStep {
                    number: 4,
                    title: "Insira o pente SO-DIMM em ângulo de 45°".to_string(),
                    detail: "Encaixe os contatos dourados em 45 graus e depois pressione o pente para baixo até as travas metálicas laterais clicarem.".to_string(),
                },
                InstallStep {
                    number: 5,
                    title: "Reconecte a bateria e feche a tampa".to_string(),
                    detail: "Ligue o notebook (a primeira inicialização pode levar até 1 minuto enquanto treina a memória) e confirme o total no Gerenciador de Tarefas.".to_string(),
                },
            ],
        },
    }
}

pub fn gpu_guide() -> InstallGuide {
    InstallGuide {
        title: "Como instalar ou trocar a Placa de Vídeo (GPU)".to_string(),
        difficulty: "Moderada".to_string(),
        estimated_time: "20 a 35 minutos".to_string(),
        tools_needed: vec![
            "Chave Philips".to_string(),
            "Software DDU (Display Driver Uninstaller) baixado antes da troca".to_string(),
        ],
        safety_warnings: vec![
            "Verifique se a sua fonte (PSU) possui potência real recomendada e conectores PCIe (6+2 pinos ou 12VHPWR).".to_string(),
            "Meça o espaço interno do gabinete em milímetros para garantir que a nova GPU caiba.".to_string(),
            "Sempre destrave a alavanca do slot PCIe x16 antes de puxar a placa antiga.".to_string(),
        ],
        steps: vec![
            InstallStep {
                number: 1,
                title: "Remova os drivers antigos com DDU".to_string(),
                detail: "Antes de abrir o PC, execute o DDU em Modo de Segurança e selecione 'Limpar e desligar (para instalar nova placa de vídeo)'.".to_string(),
            },
            InstallStep {
                number: 2,
                title: "Desligue a energia e retire a GPU antiga (se houver)".to_string(),
                detail: "Retire o cabo da tomada, solte os cabos de energia PCIe da GPU, desparafuse o espelho traseiro, pressione a trava do slot PCIe x16 e puxe a placa reta.".to_string(),
            },
            InstallStep {
                number: 3,
                title: "Encaixe a nova GPU no primeiro slot PCIe x16".to_string(),
                detail: "Use sempre o slot PCIe x16 mais próximo do processador. Pressione até a trava fechar com um clique e parafuse o espelho no gabinete.".to_string(),
            },
            InstallStep {
                number: 4,
                title: "Conecte os cabos de alimentação PCIe".to_string(),
                detail: "Plugue os cabos PCIe vindos da fonte com firmeza até travarem. Evite adaptadores improvisados.".to_string(),
            },
            InstallStep {
                number: 5,
                title: "Ligue o monitor diretamente na placa de vídeo".to_string(),
                detail: "Conecte o cabo HDMI/DisplayPort nas saídas da nova GPU (nunca na placa-mãe), inicie o Windows e instale o driver oficial NVIDIA/AMD.".to_string(),
            },
        ],
    }
}

pub fn storage_guide(is_nvme: bool) -> InstallGuide {
    if is_nvme {
        InstallGuide {
            title: "Como instalar SSD NVMe M.2".to_string(),
            difficulty: "Fácil".to_string(),
            estimated_time: "15 a 20 minutos".to_string(),
            tools_needed: vec![
                "Chave Philips pequena (PH0/PH1)".to_string(),
                "Parafuso M.2 (geralmente já vem na placa-mãe)".to_string(),
            ],
            safety_warnings: vec![
                "Desligue o PC/Notebook da energia antes de manusear o slot M.2.".to_string(),
                "Se a placa-mãe tiver dissipador M.2 com thermal pad, remova o plástico protetor do thermal pad antes de parafusar.".to_string(),
            ],
            steps: vec![
                InstallStep {
                    number: 1,
                    title: "Localize o slot M.2 livre na placa-mãe".to_string(),
                    detail: "Identifique o conector M.2 (formato 2280). Se houver dissipador metálico sobre ele, remova os parafusos do dissipador.".to_string(),
                },
                InstallStep {
                    number: 2,
                    title: "Insira o SSD NVMe em ângulo de 30°".to_string(),
                    detail: "Alinhe o chanfro do SSD com o conector M.2 e empurre suavemente até o fim.".to_string(),
                },
                InstallStep {
                    number: 3,
                    title: "Abaixe e fixe com o parafuso M.2".to_string(),
                    detail: "Pressione a ponta do SSD contra o suporte (standoff) e aperte o parafuso sem excesso de força.".to_string(),
                },
                InstallStep {
                    number: 4,
                    title: "Inicialize o disco ou clone o Windows".to_string(),
                    detail: "No Windows, abra 'Gerenciamento de Disco' para formatar em GPT/NTFS, ou use Macrium Reflect / Clonezilla para migrar o sistema do HD antigo para o NVMe.".to_string(),
                },
            ],
        }
    } else {
        InstallGuide {
            title: "Como instalar SSD SATA 2.5\"".to_string(),
            difficulty: "Fácil".to_string(),
            estimated_time: "15 a 20 minutos".to_string(),
            tools_needed: vec![
                "Chave Philips".to_string(),
                "Cabo de dados SATA (se for Desktop e não houver sobrando)".to_string(),
            ],
            safety_warnings: vec![
                "Desligue o equipamento da tomada antes de abrir.".to_string(),
                "Conectores SATA têm formato em 'L' — nunca force ao contrário.".to_string(),
            ],
            steps: vec![
                InstallStep {
                    number: 1,
                    title: "Fixe o SSD na baia de 2.5\"".to_string(),
                    detail: "Encaixe o SSD na gaveta ou suporte interno do gabinete/notebook usando os parafusos laterais.".to_string(),
                },
                InstallStep {
                    number: 2,
                    title: "Conecte o cabo SATA de dados e energia".to_string(),
                    detail: "Ligue o cabo SATA de dados na porta SATA da placa-mãe e o conector SATA de energia vindo da fonte.".to_string(),
                },
                InstallStep {
                    number: 3,
                    title: "Inicialize no Windows ou migre o sistema".to_string(),
                    detail: "Abra 'Gerenciamento de Disco' para criar o volume NTFS ou clone seu disco antigo para ter boot ultra-rápido.".to_string(),
                },
            ],
        }
    }
}

pub fn cpu_guide(socket: &str) -> InstallGuide {
    InstallGuide {
        title: format!("Como trocar o Processador (Socket {})", socket),
        difficulty: "Avançada".to_string(),
        estimated_time: "30 a 45 minutos".to_string(),
        tools_needed: vec![
            "Chave Philips".to_string(),
            "Pasta térmica de qualidade".to_string(),
            "Álcool isopropílico e papel absorvente sem fiapos".to_string(),
            "Pendrive FAT32 (caso precise atualizar a BIOS antes)".to_string(),
        ],
        safety_warnings: vec![
            "ATUALIZE A BIOS DA PLACA-MÃE ANTES DE REMOVER O PROCESSADOR ANTIGO para garantir suporte ao novo CPU.".to_string(),
            "Nunca toque nos pinos do socket ou na parte dourada inferior do processador.".to_string(),
            "Em processadores AMD AM4, aqueça levemente o PC antes de desligar e gire o cooler devagar para não puxar o CPU colado.".to_string(),
        ],
        steps: vec![
            InstallStep {
                number: 1,
                title: "Atualize a BIOS com o processador antigo instalado".to_string(),
                detail: "Baixe a versão mais recente da BIOS no site da fabricante da placa-mãe e atualize usando o utilitário da BIOS.".to_string(),
            },
            InstallStep {
                number: 2,
                title: "Remova o cooler e limpe a pasta térmica antiga".to_string(),
                detail: "Desconecte o cabo CPU_FAN, solte os parafusos do cooler em padrão cruzado e limpe a base do cooler com álcool isopropílico.".to_string(),
            },
            InstallStep {
                number: 3,
                title: "Levante a alavanca do socket e instale o novo CPU".to_string(),
                detail: "Alinhe o triângulo dourado no canto do processador com a marcação do socket. Ele deve assentar sem nenhuma pressão; depois baixe a alavanca.".to_string(),
            },
            InstallStep {
                number: 4,
                title: "Aplique pasta térmica e reinstale o cooler".to_string(),
                detail: "Aplique uma gota do tamanho de uma ervilha no centro do processador, aperte o cooler em X e reconecte o cabo CPU_FAN.".to_string(),
            },
            InstallStep {
                number: 5,
                title: "Verifique temperaturas e reative XMP/EXPO".to_string(),
                detail: "Na primeira inicialização a BIOS detectará o novo CPU. Confirme a temperatura em repouso (35°C–50°C) e reative o perfil XMP/EXPO da RAM.".to_string(),
            },
        ],
    }
}
