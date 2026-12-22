# Estudo de caso: Skin Deep

Skin Deep é o projeto que já existia neste repositório antes dele virar uma referência para autoria de mods. Use como exemplo de implementação maior, não como boilerplate universal.

## Alvo e confiança do pin

- Starling consultado: tag `v0.9.3`, commit `e8f7d1528fd3384287110e52b62f770e0bae0df6`.
- Merge-base Sunrise observado: `aff57eae59149730051b2b8c03f274455f87a7af`.
- Não foi encontrado SDK publicado nem para esse merge-base nem para o commit completo do Starling.
- Foi escolhido provisoriamente Sunrise `814d486a73389a36d02a4e5b1e04e43edd13a439`, cujo SDK existe. Isso **não prova** que o SDK corresponda ao engine embarcado pelo APK Starling 0.9.3.
- Rust declarado no CI do pin consultado: `1.99.1`.

Verifique `sunrise-mod.toml` e `.github/workflows/build.yml` para os valores ativos. Não copie esse pin para outra versão do jogo sem pesquisa própria.

## O que o exemplo implementa

- Alternância por mapping de tecla configurável e controle HUD/touch em fase experimental.
- Estado da forma sincronizado com payloads tipados, com dados server/client separados.
- Substituição visual do corpo por voxels baseados na skin estática `assets/skindeep/skin554.png`; `tools/skin_to_voxels.py` gera `assets/skindeep/skin_voxels.bin`.
- Configuração de limite de voxels.
- Efeito visual de dispersão em quedas fortes, sem cancelar ou mudar dano de queda.

O ponto útil para aprender rendering seguro é `render_player_pre` em `src/lib.rs`: o vanilla só é cancelado se a casca customizada reportar submissão completa; se não, o hook deixa o modelo original desenhar.

## Limitações

- A skin é estática e compartilhada por quem usa o mesmo pacote; não é lida da skin dinâmica de cada jogador remoto.
- Camadas externas da skin, braços slim, animação articulada e braços voxelizados em primeira pessoa não são reproduzidos.
- Compatibilidade do pin com o APK e funcionamento visual precisam de validação no Starling real.
- Toque no botão HUD requer validação no aparelho; o mapping de tecla é a alternativa.
- Fases posteriores do mod original não foram portadas.

## Status de build conhecido

A execução de Actions [`51192964253`](https://github.com/kayqueofittk/Skin-deep-for-starling-private-/actions/runs/51192964253) passou pelo `cargo sunrise-mod check`, `cargo sunrise-mod build`, verificação do pacote e upload do artifact. Isso confirma o build do pacote naquele commit; **não** confirma instalação ou funcionamento no aparelho. Artifacts de Actions expiram conforme a retenção configurada.

O repositório e o port são privados para teste pessoal. Não redistribua o JAR original ou arquivos de terceiros; respeite as licenças aplicáveis.
