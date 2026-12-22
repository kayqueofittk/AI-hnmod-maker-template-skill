# Skin Deep — port privado para Sunrise / Starling

Port nativo em Rust de **Skin Deep 0.7.0 para Minecraft 26.3**, limitado à **fase 1**. O JAR original e os três exemplos `.hnmod` foram lidos dos arquivos que você compartilhou pelo Drive. Os pacotes `client/dev` do JAR foram excluídos da análise.

> **Estado deste checkout:** código-fonte e recursos da fase 1 preparados. Este sandbox não tem `cargo`, `rustc` ou `cargo-sunrise-mod`, então o check/build local não foi executado. Configurei o GitHub Actions para instalar o toolchain compatível com o pin provisório, rodar check/build e anexar um `.hnmod` como artifact; o primeiro resultado depende de uma execução bem-sucedida do workflow. `uses.json` não foi escrito à mão.

## Alvo nativo

- `side = "both"`
- API `0.2`
- Minecraft `26.3`
- `native.sunrise = 814d486a73389a36d02a4e5b1e04e43edd13a439` (**provisório; validar no aparelho**)

### Investigação do pin do Starling 0.9.3

Consultei o repositório [`starling-client/starling`](https://github.com/starling-client/starling) na tag [`v0.9.3`](https://github.com/starling-client/starling/tree/v0.9.3), que aponta para o commit [`e8f7d152`](https://github.com/starling-client/starling/commit/e8f7d1528fd3384287110e52b62f770e0bae0df6), de 16/12/2026. A árvore do Starling conserva o histórico Sunrise: o merge-base da tag com o histórico upstream é [`aff57eae59149730051b2b8c03f274455f87a7af`](https://github.com/sunrise-org/sunrise/commit/aff57eae59149730051b2b8c03f274455f87a7af), o merge Sunrise mais novo identificado na sincronização de 04/12/2026. O commit de integração no Starling é [`5a6288a`](https://github.com/starling-client/starling/commit/5a6288a48e29ff8c73c134fccf929460c8cd2f26), cuja mensagem nomeia o ramo `sunrise-lod`.

Não encontrei um SDK publicado para `aff57eae…` (`sdk-aff57eae…` retorna 404), nem um SDK para o commit completo do Starling `e8f7d152…`. O SDK publicado mais próximo entre os exemplos é [`sdk-814d486…`](https://github.com/sunrise-org/sunrise/releases/tag/sdk-814d486a73389a36d02a4e5b1e04e43edd13a439), usado pelo Avaritia; AppleSkin e Clumps usam o pin mais antigo `ba1f24e…`. Por isso, seguindo a alternativa autorizada, o manifesto usa **814d486 como pin provisório**. A tag do Starling tem milhares de commits posteriores ao merge-base; esta investigação não prova que o SDK corresponda ao engine embarcado pelo APK. Você deve testar a instalação/compilação no Starling 0.9.3 antes de tratar o pin como confirmado.

## Fase 1 implementada no fonte

- Mapping `G` reconfigurável na tela de controles e um botão no HUD para toque/pointer.
- Forma sincronizada pelo servidor com payload tipado. O mod precisa estar instalado nos dois lados para alternar e replicar o estado.
- Corpo de jogador substituído por uma casca voxelizada baseada na skin fornecida (`assets/skindeep/skin554.png`). As cores por face são pré-calculadas em `assets/skindeep/skin_voxels.bin`.
- Limite ajustável em **Options > Mods > Skin Deep**, entre 128 e 2048 células; o padrão é 1024.
- Queda de pelo menos 6 blocos na forma de enxame provoca dispersão visual temporária. O hook não cancela nem altera o dano de queda.

## Diferenças e limitações conhecidas

- O JAR original captura a geometria/skin renderizada pelo cliente e lê pixels de texturas dinâmicas. O API público do Sunrise no pin consultado não oferece leitura dos pixels da skin ativa. Este port usa a PNG fornecida como recurso estático: trocar sua skin no launcher exige substituir a PNG e regenerar o binário com `python3 tools/skin_to_voxels.py assets/skindeep/skin554.png assets/skindeep/skin_voxels.bin` (o script de build requer Pillow).
- O conversor usa o mapeamento clássico de braços largos e as camadas base da skin. A camada externa (chapéu/jaqueta/calça/luvas), braço slim, animação articulada de membros e braços em primeira pessoa ainda não são reproduzidos.
- O corpo é visual; não há alteração da hitbox, câmera, mira ou física do jogador. O render usa o sprite vanilla `block/white_concrete` como atlas branco para aplicar as cores da skin. Se o sprite não estiver disponível ou qualquer quad não for aceito, o hook mantém o modelo vanilla em vez de cancelar o personagem — isso evita deixar o jogador invisível por falha de submissão. Os braços em primeira pessoa continuam sendo vanilla e não são voxelizados.
- O botão do HUD depende de o Starling encaminhar toques como eventos de botão esquerdo/pointer. A API do evento global de mouse não entrega a coordenada do clique no callback `pre`; portanto a interação por toque ainda precisa ser confirmada no aparelho e pode exigir ajuste no encaminhamento de input do Starling. O mapping configurável continua disponível como alternativa.
- A aparência replicada usa a mesma PNG empacotada para todos os jogadores que instalam este build. A skin particular de cada jogador remoto não é obtida pela API.
- As fases 2–5 — transferência, escalada, disfarces, barco/asas, formas de mobs, árvore de habilidades, XP, telas e comandos — **não foram portadas**.

## Build e limitações do ambiente

**Você tem razão: o Starling oferece compilação nativa pelo próprio app.** Na página Mods, o botão **Compile** envia os mods nativos ativos ao serviço de build do Starling; o resultado é baixado e selecionado para a próxima inicialização. Isso é a etapa de compilar o jogo com o mod — não gera o pacote-fonte `.hnmod` nem substitui a validação/empacotamento do projeto.

Fluxo pretendido: validar e empacotar este projeto em `.hnmod` com o mod-tool Sunrise; importar o arquivo no Starling; ativar Skin Deep; então usar **Compile** na página Mods e testar no próximo início. O modo **Use GitHub (slower)** também aparece nessa tela, mas não é necessário para este mod privado local.

O workflow [`.github/workflows/build.yml`](.github/workflows/build.yml) roda em `push` nesta branch e por `workflow_dispatch`. Ele instala Rust 1.99.1 e `cargo-sunrise-mod` compilado do commit `814d486…`, executa `cargo sunrise-mod check` e `cargo sunrise-mod build`, verifica o `uses.json` dentro do pacote e publica o artifact **`skindeep-hnmod`**. O Sunrise gera um `.smod`; o workflow preserva o conteúdo do pacote e copia para `.hnmod`, a extensão que o Starling importa. O primeiro artifact só existirá depois que uma execução do workflow passar.

Este sandbox local continua sem `cargo`, `rustc` ou `cargo-sunrise-mod`, portanto não rodei os dois comandos aqui. `uses.json` não foi escrito à mão. A imagem e o binário voxel pequenos em `assets/` são recursos do mod, não dependências de runtime.

Referências: [`docs/starling-native-mods.md`](https://github.com/starling-client/starling/blob/v0.9.3/docs/starling-native-mods.md) descreve o botão **Compile** na página Mods e o serviço que monta a biblioteca para o próximo início; a documentação do mod-tool confirma que `cargo sunrise-mod build` gera o `.smod` em `target/sunrise-mod/` e gera o `uses.json` a partir do código.

O port é privado, para teste pessoal. O JAR original não é redistribuído por este projeto; preserve os termos do mod original.
