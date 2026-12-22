# Starling Native Modding Kit — referência para humanos e IAs

Este repositório serve como ponto de partida para **entender, criar, validar e empacotar mods nativos do Starling/Sunrise**. A implementação Skin Deep continua aqui como estudo de caso real; ela não é um template genérico para substituir sem cuidado.

## Comece por aqui

- **Prompt copiável para outra IA:** [`docs/AI_MODDING_PROMPT.md`](docs/AI_MODDING_PROMPT.md)
- **Guia de autoria e compilação:** [`docs/MOD_AUTHORING_GUIDE.md`](docs/MOD_AUTHORING_GUIDE.md)
- **Exemplos de hooks, estado/rede e render:** [`examples/README.md`](examples/README.md)
- **Estudo de caso Skin Deep, pin e limitações:** [`docs/SKIN_DEEP_CASE_STUDY.md`](docs/SKIN_DEEP_CASE_STUDY.md)

## O que significa “compilar”

Há duas etapas distintas:

1. **Construir o pacote do mod:** `cargo sunrise-mod check` valida o projeto e gera metadata; `cargo sunrise-mod build` cria um `.smod`. Para importar no Starling, o workflow empacota o mesmo conteúdo com extensão `.hnmod` e publica o artifact `skindeep-hnmod`.
2. **Compilar o jogo com o mod:** no Starling, importe/ative o `.hnmod` e use **Mods → Compile**. O app envia os mods nativos ativos ao serviço do Starling e prepara uma biblioteca para a próxima inicialização. Gerar o `.hnmod` não prova, por si só, que o mod funciona no aparelho.

Passo a passo local, workflow e obtenção do artifact: [Guia de autoria e compilação](docs/MOD_AUTHORING_GUIDE.md#compilar-e-testar).

## Estrutura do repositório

```text
sunrise-mod.toml            manifesto e pin Sunrise deste estudo de caso
Cargo.toml                  crate Rust e dependência do SDK preparado pelo mod-tool
src/lib.rs                  implementação Skin Deep; fonte de exemplos reais
assets/skindeep/            PNG e tabela voxel usadas pelo caso
examples/                   padrões de API com contexto e links para o código fonte
tools/                      conversor de skin e testes Python
.github/workflows/build.yml check/build e artifact .hnmod no GitHub Actions
docs/                       prompt de IA, guia e notas do estudo de caso
```

> O pin `814d486a73389a36d02a4e5b1e04e43edd13a439` em `sunrise-mod.toml` é **provisório para Starling 0.9.3**, não uma garantia de compatibilidade com qualquer versão. Para um projeto novo, confirme primeiro a versão do Starling, a API Sunrise e o SDK publicado correspondente. Veja as instruções no prompt e no estudo de caso.

## Verificações disponíveis

- Python: `python3 -m unittest discover -s tests -v` (requer Pillow).
- Rust/empacotamento: `cargo sunrise-mod check` e `cargo sunrise-mod build`, com a toolchain compatível com o pin escolhido.
- Integração final: importar o artifact `.hnmod`, ativar o mod, compilar pelo Starling e testar no aparelho. **Somente o último passo confirma o comportamento no cliente.**

O workflow executa check/build no GitHub Actions e publica um artifact de 14 dias. Para builds reproduzíveis, consulte o pin e a versão Rust registrados no manifesto/workflow; não copie um pin de exemplo para outra versão do Starling sem validação.

## Escopo e distribuição

Este checkout ainda contém o port privado Skin Deep para uso como exemplo. O código, o JAR original e os pacotes de terceiros têm licenças próprias; não copie nem redistribua conteúdo sem autorização. Exemplos didáticos deste repositório são trechos curtos baseados na API/pin anotados, não uma promessa de compatibilidade universal.
