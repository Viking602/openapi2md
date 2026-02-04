# OpenAPI2MD

<p align="center">
  <strong>将 OpenAPI 规范转换为精美的 Markdown 文档</strong>
</p>

<p align="center">
  <a href="./README.md">English</a> | <a href="./README.zh-CN.md">简体中文</a>
</p>

---

## 简介

OpenAPI2MD 是一个命令行工具，用于将 OpenAPI 3.0 规范（YAML 格式）转换为结构良好的 Markdown 文档。它可以自动生成包含服务分组、请求/响应示例和模式引用的 API 文档。

## 特性

- 🚀 **快速轻量** - 使用 Rust 编写，性能卓越
- 📚 **服务分组** - 根据 OpenAPI 标签自动分组 API 端点
- 📝 **JSON 示例** - 为请求和响应体生成 JSONC 示例
- 🔗 **模式链接** - 使用可点击链接交叉引用模式
- 📑 **目录生成** - 可选的目录生成功能，便于导航
- 🎨 **简洁输出** - 生成美观、易读的 Markdown

## 安装

### 从源码安装

```bash
git clone https://github.com/yourusername/openapi2md.git
cd openapi2md
cargo build --release
```

编译后的二进制文件将位于 `target/release/openapi2md`。

### 前置要求

- Rust 1.70+（从源码构建时需要）

## 使用方法

### 基本用法

```bash
openapi2md -i openapi.yaml -o api.md
```

### 命令行选项

```
选项：
  -i, --input <INPUT>      OpenAPI 输入文件路径 [默认: ./openapi.yaml]
  -o, --output <OUTPUT>    Markdown 输出文件路径 [默认: ./openapi.md]
      --toc                包含目录
      --schemas            包含模式（Schemas）部分
  -h, --help               打印帮助信息
  -V, --version            打印版本信息
```

### 示例

生成包含目录的文档：

```bash
openapi2md -i spec.yaml -o docs.md --toc
```

生成包含模式引用的文档：

```bash
openapi2md -i spec.yaml -o docs.md --toc --schemas
```

## 输入格式

OpenAPI2MD 接受 YAML 格式的 OpenAPI 3.0 规范。该工具使用标签将操作分组为服务。

OpenAPI 示例片段：

```yaml
openapi: "3.0.0"
info:
  title: Pet Store API
  version: "1.0.0"
tags:
  - name: Pets
    description: Operations about pets
paths:
  /pets:
    get:
      tags:
        - Pets
      summary: List all pets
      responses:
        "200":
          description: A list of pets
```

## 输出格式

生成的 Markdown 包含：

- API 标题和版本
- 按标签分组的服务部分
- 操作详情（方法、路径、摘要、描述）
- 包含类型和描述的参数表
- 请求/响应体的 JSONC 示例
- 模式引用部分（可选）

## 开发

### 构建

```bash
cargo build --release
```

### 测试

```bash
cargo test
```

## 许可证

本项目采用 MIT 许可证 - 详情请参见 [LICENSE](LICENSE) 文件。

## 贡献

欢迎贡献！请随时提交 Pull Request。

## 致谢

- 使用 [openapiv3](https://crates.io/crates/openapiv3) 进行 OpenAPI 解析
- CLI 由 [clap](https://crates.io/crates/clap) 提供支持
