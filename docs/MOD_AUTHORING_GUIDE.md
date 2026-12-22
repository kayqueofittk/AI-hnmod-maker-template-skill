# Guia de autoria de mods nativos para Starling/Sunrise

Este guia descreve o caminho que este repositório usa. Sunrise e Starling mudam com o tempo; a verdade para um projeto é o **pin exato** em `sunrise-mod.toml` e os arquivos/documentação do SDK que o mod-tool baixa para esse pin.

## 1. Alvo, pin e compatibilidade

Antes de criar código, registre:

- versão/tag do Starling e commit de origem, se conhecido;
- versão do Minecraft/engine embarcado;
- pin Sunrise compatível e SDK publicado;
- versão Rust requerida pelo pin;
- `api`, `side` e `capabilities` usados pelo projeto.

Não deduza o pin do Starling apenas pelo exemplo de outro mod. Se não houver SDK publicado compatível, descreva a lacuna e use um pin provisório somente quando o usuário aprovar. `docs/SKIN_DEEP_CASE_STUDY.md` mostra a investigação feita para este repo; essa evidência é específica desse alvo.

Pontos de partida para este exemplo (sempre confira a versão correspondente ao projeto):

- [Starling 0.9.3 — native mods](https://github.com/starling-client/starling/blob/v0.9.3/docs/starling-native-mods.md)
- [Sunrise `814d486` — writing hooks](https://github.com/sunrise-org/sunrise/blob/814d486a73389a36d02a4e5b1e04e43edd13a439/docs/modding/src/start/writing-hooks.md)
- [Sunrise `814d486` — model drawing](https://github.com/sunrise-org/sunrise/blob/814d486a73389a36d02a4e5b1e04e43edd13a439/docs/modding/src/how-to/client/model-drawing.md)
- [Sunrise SDK release for `814d486`](https://github.com/sunrise-org/sunrise/releases/tag/sdk-814d486a73389a36d02a4e5b1e04e43edd13a439)

## 2. Estrutura mínima

Este projeto ilustra a estrutura habitual:

- `sunrise-mod.toml`: id, nome, versão, lado, versão de API e configuração nativa;
- `Cargo.toml`: crate Rust e dependência do Sunrise Mod API que o mod-tool resolve/prepara;
- `src/lib.rs`: hooks e lógica do mod;
- `assets/<mod_id>/...`: recursos com caminho/nome aceitos pelo Sunrise e organizados sob namespace;
- `.github/workflows/build.yml`: CI para check, build e upload do pacote;
- `tests/` e `tools/`: testes e conversores de assets de build, não dependências de runtime.

Comece por copiar a estrutura de um projeto com o **mesmo SDK**, não por reusar o manifesto de Skin Deep. Mantenha id, namespace, canal de rede, nomes de assets e chaves de configuração consistentes.

## 3. Hooks e API

1. Descubra o trait `Hooks` e os tipos públicos exportados pelo SDK gerado no pin. A assinatura de um hook pode mudar entre pins.
2. Implemente apenas hooks necessários; handlers são chamados em fases específicas e podem rodar por entidade/frame.
3. Mantenha callbacks de render rápidos e sem IO. Pré-calcule recursos grandes em build time quando fizer sentido.
4. Para hooks canceláveis, siga a semântica documentada. Em renderização substitutiva, mantenha o vanilla se o desenho customizado falhar ou estiver incompleto.
5. Não confunda evento de input, evento de jogo e render pass. Teste separadamente a ação local, sincronização servidor-cliente e resultado visual.

Exemplos de hooks, configuração, payloads e render seguro: [`examples/README.md`](../examples/README.md).

## 4. Compilar e testar

### Build do pacote no computador/CI

Use Rust que o SDK pinado declara. Neste caso de estudo, o workflow lê Rust **1.99.1** do Sunrise pinado e instala o mod-tool daquele commit. Para outro pin, ajuste a toolchain depois de conferir sua versão de CI. O exemplo equivalente do workflow é:

```bash
SUNRISE_PIN="<commit exato do SDK aprovado>"
cargo install \
  --git https://github.com/sunrise-org/sunrise \
  --rev "$SUNRISE_PIN" \
  --locked \
  cargo-sunrise-mod

cargo sunrise-mod check
cargo sunrise-mod build
```

O caminho normal de saída documentado pelo mod-tool é `target/sunrise-mod/<id>.smod`. `check` não é o build do jogo. Não crie `uses.json` manualmente se o tool o gera.

Este repo publica Actions automaticamente em pushes e também oferece `workflow_dispatch`. Para Skin Deep, o job:

1. instala Rust e `cargo-sunrise-mod` do pin;
2. roda `cargo sunrise-mod check` e `cargo sunrise-mod build`;
3. verifica o pacote e os metadados gerados;
4. disponibiliza o artifact `skindeep-hnmod`.

No build manual, `.hnmod` é a extensão de importação documentada pelo fluxo Starling deste projeto. O workflow copia o pacote gerado para essa extensão; confirme o formato aceito pelo Starling alvo antes de adaptar a outro release. O artifact fica em **GitHub → Actions → execução do workflow → Artifacts**.

### Instalação/compilação pelo Starling

1. Baixe e extraia o artifact da execução de CI.
2. Importe o arquivo `.hnmod` pelo fluxo de mods do Starling e ative o mod.
3. Na página **Mods**, toque **Compile**. O Starling compila a biblioteca do jogo com os mods nativos ativos e a seleciona para o próximo início. (A opção **Use GitHub (slower)** é outro caminho apresentado pelo app.)
4. Reinicie quando o app indicar e teste o comportamento esperado dentro do jogo.
5. Em multiplayer, verifique se o servidor e os clientes têm o mod quando a lógica depende de hooks/payloads dos dois lados.

O fluxo e os nomes de tela podem variar entre versões. Use a documentação do release instalado. **CI verde confirma apenas check/build/empacotamento; não confirma importação nem funcionamento no aparelho.**

## 5. Depuração

Quando `check` ou `build` falhar:

- obtenha o log inteiro do step em Actions, além da annotation resumida;
- corrija o primeiro erro real, não warnings ou efeitos posteriores;
- valide signatures/tipos com a API gerada no pin do projeto;
- após ajustar recursos, confira o caminho e namespace validados pelo SDK;
- execute novamente os testes e a workflow no branch atual;
- não declare `.hnmod` gerado até verificar o artifact da execução bem-sucedida.

Quando o pacote compilar mas o visual estiver errado, teste primeiro uma ação pequena isolada (hook sem cancelamento, desenho sem pose, sprite/tint conhecidos) e preserve o comportamento vanilla como fallback.

## 6. Limites do exemplo atual

Skin Deep é um estudo de caso privado, não um mod de exemplo minimalista: contém payloads tipados, estados, input, configuração, conversão de skin e rendering. Leia a [nota do estudo](SKIN_DEEP_CASE_STUDY.md) e os exemplos didáticos antes de usar seu código como ponto de partida. Não copie/redistribua o JAR original ou `.hnmod`s de terceiros; consulte suas licenças.
