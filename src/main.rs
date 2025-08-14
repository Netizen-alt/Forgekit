

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use eframe::{egui, NativeOptions};
use eframe::egui::{FontData, FontDefinitions, FontFamily};

#[derive(Clone, Debug)]
struct Template {
    name: &'static str,
    kind: &'static str, // "frontend" | "backend"
    id:   &'static str,
    files: &'static [TemplateFile],
}

#[derive(Clone, Debug)]
struct TemplateFile {
    path: &'static str,
    content: &'static str,
}

#[derive(Default)]
struct AppState {
    project_name: String,
    out_dir: String,
    frontend_idx: usize,
    backend_idx: usize,
    status: String,
    logs: Vec<String>,
}

impl AppState {
    fn log<S: Into<String>>(&mut self, s: S) { self.logs.push(s.into()); }
    fn clear_logs(&mut self) { self.logs.clear(); }
}

impl eframe::App for AppState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("ForgeKit — ตัวสร้างโปรเจกต์ (Rust GUI)");
            ui.separator();

            ui.label("ชื่อโปรเจกต์");
            ui.text_edit_singleline(&mut self.project_name);

            ui.add_space(6.0);
            ui.label("โฟลเดอร์ปลายทาง (เช่น C:/Work หรือ /home/user/Work)");
            ui.text_edit_singleline(&mut self.out_dir);

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Frontend:");
                egui::ComboBox::from_id_source("frontend_combo")
                    .selected_text(FRONTENDS[self.frontend_idx].name)
                    .show_ui(ui, |ui| {
                        for (i, t) in FRONTENDS.iter().enumerate() {
                            ui.selectable_value(&mut self.frontend_idx, i, t.name);
                        }
                    });

                ui.separator();

                ui.label("Backend:");
                egui::ComboBox::from_id_source("backend_combo")
                    .selected_text(BACKENDS[self.backend_idx].name)
                    .show_ui(ui, |ui| {
                        for (i, t) in BACKENDS.iter().enumerate() {
                            ui.selectable_value(&mut self.backend_idx, i, t.name);
                        }
                    });
            });

            ui.add_space(12.0);
            if ui.button("สร้างโปรเจกต์").clicked() {
                self.clear_logs();
                match generate(self) {
                    Ok(_) => { self.status = "✅ สร้างสำเร็จ".to_string(); self.log("[ok] Project created"); },
                    Err(e) => { self.status = format!("❌ ผิดพลาด: {e}"); self.log(format!("[err] {e}")); },
                }
            }

            ui.add_space(8.0);
            if !self.status.is_empty() { ui.label(&self.status); }

            ui.add_space(8.0);
            egui::CollapsingHeader::new("Logs")
                .default_open(true)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                        let mono = egui::TextStyle::Monospace;
                        for line in &self.logs {
                            ui.label(egui::RichText::new(line).monospace());
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("ล้าง log").clicked() { self.clear_logs(); }
                    });
                });

            ui.add_space(8.0);
            ui.collapsing("หมายเหตุสำคัญ", |ui| {
                ui.label("MVP นี้สร้างโครงพื้นฐานพร้อมไฟล์เริ่มต้นให้ใช้งานทันที");
                ui.label("หากต้องการรันคำสั่งจริงของ stack (npm/pnpm/yarn/bun/cargo/go ฯลฯ) ให้ต่อด้วย std::process::Command ได้");
            });
        });
    }
}

// สำคัญ: ให้ main คืนค่า eframe::Result เพื่อเลี่ยงแปลง error เป็น anyhow::Error (ซึ่งต้อง Send + Sync)
fn main() -> eframe::Result<()> {
    let mut app = AppState::default();
    app.project_name = "my-app".into();
    app.out_dir = default_out_dir().display().to_string();

    let options = NativeOptions::default();
    eframe::run_native(
        "ForgeKit",
        options,
        Box::new(|cc| {
            // โหลดฟอนต์ไทย
            let mut fonts = FontDefinitions::default();
            fonts.font_data.insert(
                "sarabun".to_owned(),
                FontData::from_static(include_bytes!("../fonts/THSarabunNew.ttf")),
            );
            fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "sarabun".to_owned());
            fonts.families.get_mut(&FontFamily::Monospace).unwrap().push("sarabun".to_owned());
            cc.egui_ctx.set_fonts(fonts);
            Box::new(app)
        }),
    )
}

fn default_out_dir() -> PathBuf {
    dirs::desktop_dir().unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

fn generate(app: &mut AppState) -> Result<()> {
    let proj = sanitize(&app.project_name);
    if proj.is_empty() { anyhow::bail!("กรุณากรอกชื่อโปรเจกต์"); }
    if app.out_dir.trim().is_empty() { anyhow::bail!("กรุณากรอกโฟลเดอร์ปลายทาง"); }

    app.log(format!("สร้างโปรเจกต์: {}", proj));

    let base = Path::new(&app.out_dir).join(&proj);
    let fe_dir = base.join("frontend");
    let be_dir = base.join("backend");

    fs::create_dir_all(&fe_dir).with_context(|| format!("สร้าง {:?}", fe_dir))?; app.log("✔ สร้างโฟลเดอร์ frontend");
    fs::create_dir_all(&be_dir).with_context(|| format!("สร้าง {:?}", be_dir))?; app.log("✔ สร้างโฟลเดอร์ backend");

    let fe = &FRONTENDS[app.frontend_idx];
    let be = &BACKENDS[app.backend_idx];
    app.log(format!("เลือก Frontend: {}", fe.name));
    app.log(format!("เลือก Backend: {}", be.name));

    write_template(&fe_dir, fe)?; app.log("✔ เขียนไฟล์ Frontend เสร็จ");
    write_template(&be_dir, be)?; app.log("✔ เขียนไฟล์ Backend เสร็จ");

    let readme = base.join("README.md");
    let readme_text = format!(
        "# {}\n\nสร้างด้วย ForgeKit (Rust GUI)\n\n## Frontend\n- {} ({})\n\n## Backend\n- {} ({})\n\nโครงสร้างโฟลเดอร์:\n\n```\n{}/\n  frontend/\n  backend/\n```\n",
        proj, fe.name, fe.id, be.name, be.id, proj
    );
    write_str(&readme, &readme_text)?; app.log("✔ เขียน README.md เสร็จ");

    Ok(())
}

fn write_template(base: &Path, t: &Template) -> Result<()> {
    for f in t.files {
        let path = base.join(f.path);
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        write_str(&path, f.content)?;
    }
    Ok(())
}

fn write_str(path: &Path, content: &str) -> Result<()> {
    let mut file = File::create(path).with_context(|| format!("เขียนไฟล์ {:?}", path))?;
    file.write_all(content.as_bytes())?;
    Ok(())
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect()
}

// -------------------------
//          TEMPLATES
// -------------------------

static FRONTENDS: &[Template] = &[
    Template { // React + Vite (minimal)
        name: "React (Vite)", kind: "frontend", id: "react-vite",
        files: &[
            TemplateFile { path: "package.json", content: r#"{
  \"name\": \"frontend\",
  \"private\": true,
  \"scripts\": { \"dev\": \"vite\", \"build\": \"vite build\", \"preview\": \"vite preview\" },
  \"devDependencies\": { \"vite\": \"^5.0.0\" },
  \"dependencies\": { \"react\": \"^18.0.0\", \"react-dom\": \"^18.0.0\" }
}
"# },
            TemplateFile { path: "index.html", content: r#"<!doctype html>
<html>
  <head>
    <meta charset=\"utf-8\" />
    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />
    <title>React + Vite</title>
  </head>
  <body>
    <div id=\"root\"></div>
    <script type=\"module\">import React from 'react';import {createRoot} from 'react-dom/client';function App(){return React.createElement('h1',null,'Hello React+Vite');}createRoot(document.getElementById('root')).render(React.createElement(App));</script>
  </body>
</html>
"# },
        ]
    },
    Template { // Vue + Vite (minimal)
        name: "Vue (Vite)", kind: "frontend", id: "vue-vite",
        files: &[
            TemplateFile { path: "package.json", content: r#"{
  \"name\": \"frontend\",
  \"private\": true,
  \"scripts\": { \"dev\": \"vite\", \"build\": \"vite build\", \"preview\": \"vite preview\" },
  \"devDependencies\": { \"vite\": \"^5.0.0\" },
  \"dependencies\": { \"vue\": \"^3.0.0\" }
}
"# },
            TemplateFile { path: "index.html", content: r#"<!doctype html>
<html>
  <head>
    <meta charset=\"utf-8\" />
    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />
    <title>Vue + Vite</title>
  </head>
  <body>
    <div id=\"app\"></div>
    <script type=\"module\">import {createApp} from 'vue';createApp({template:'<h1>Hello Vue+Vite</h1>'}).mount('#app');</script>
  </body>
</html>
"# },
        ]
    },
    Template { // Svelte + Vite (minimal)
        name: "Svelte (Vite)", kind: "frontend", id: "svelte-vite",
        files: &[
            TemplateFile { path: "package.json", content: r#"{
  \"name\": \"frontend\",
  \"private\": true,
  \"scripts\": { \"dev\": \"vite\", \"build\": \"vite build\", \"preview\": \"vite preview\" },
  \"devDependencies\": { \"vite\": \"^5.0.0\" },
  \"dependencies\": { \"svelte\": \"^4.0.0\" }
}
"# },
            TemplateFile { path: "index.html", content: r#"<!doctype html>
<html>
  <head>
    <meta charset=\"utf-8\" />
    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />
    <title>Svelte + Vite</title>
  </head>
  <body>
    <div id=\"app\">Hello Svelte+Vite</div>
  </body>
</html>
"# },
        ]
    },
    Template { // Nuxt 3 (minimal)
        name: "Nuxt 3", kind: "frontend", id: "nuxt3",
        files: &[
            TemplateFile { path: "package.json", content: r#"{
  \"name\": \"frontend\",
  \"private\": true,
  \"scripts\": { \"dev\": \"nuxi dev\", \"build\": \"nuxi build\", \"preview\": \"nuxi preview\" },
  \"devDependencies\": { \"nuxt\": \"^3.11.0\" }
}
"# },
            TemplateFile { path: "nuxt.config.ts", content: r#"// minimal nuxt config
export default defineNuxtConfig({})
"# },
            TemplateFile { path: "app.vue", content: r#"<template>
  <h1>Hello Nuxt 3</h1>
</template>
"# },
        ]
    },
];

static BACKENDS: &[Template] = &[
    Template { // Node + Express (minimal)
        name: "Node + Express", kind: "backend", id: "node-express",
        files: &[
            TemplateFile { path: "package.json", content: r#"{
  \"name\": \"backend\",
  \"private\": true,
  \"type\": \"module\",
  \"scripts\": { \"dev\": \"node server.js\" },
  \"dependencies\": { \"express\": \"^4.19.0\" }
}
"# },
            TemplateFile { path: "server.js", content: r#"import express from 'express';
const app = express();
const PORT = process.env.PORT || 3000;
app.get('/', (_, res) => res.json({ ok: true, msg: 'Hello from Express' }));
app.listen(PORT, () => console.log('Server on ' + PORT));
"# },
            TemplateFile { path: ".gitignore", content: ".env\nnode_modules\n" },
        ]
    },
    Template { // Node + Fastify (JS)
        name: "Node + Fastify", kind: "backend", id: "node-fastify",
        files: &[
            TemplateFile { path: "package.json", content: r#"{
  \"name\": \"backend\",
  \"private\": true,
  \"type\": \"module\",
  \"scripts\": { \"dev\": \"node server.js\" },
  \"dependencies\": { \"fastify\": \"^4.27.0\" }
}
"# },
            TemplateFile { path: "server.js", content: r#"import Fastify from 'fastify';
const app = Fastify();
app.get('/', async (_req, _rep) => ({ ok: true, msg: 'Hello from Fastify' }));
app.listen({ port: Number(process.env.PORT) || 3000, host: '0.0.0.0' }).then(() => console.log('Fastify on 3000'));
"# },
            TemplateFile { path: ".gitignore", content: ".env\nnode_modules\n" },
        ]
    },
    Template { // Node + Fastify (TypeScript)
        name: "Node + Fastify (TS)", kind: "backend", id: "node-fastify-ts",
        files: &[
            TemplateFile { path: "package.json", content: r#"{
  \"name\": \"backend\",
  \"private\": true,
  \"type\": \"module\",
  \"scripts\": { \"dev\": \"ts-node-dev --respawn src/server.ts\" },
  \"dependencies\": { \"fastify\": \"^4.27.0\" },
  \"devDependencies\": { \"typescript\": \"^5.4.0\", \"ts-node-dev\": \"^2.0.0\" }
}
"# },
            TemplateFile { path: "tsconfig.json", content: r#"{
  \"compilerOptions\": {
    \"target\": \"ES2020\",
    \"module\": \"ES2020\",
    \"moduleResolution\": \"Bundler\",
    \"esModuleInterop\": true,
    \"strict\": true,
    \"outDir\": \"dist\"
  },
  \"include\": [\"src\"]
}
"# },
            TemplateFile { path: "src/server.ts", content: r#"import Fastify from 'fastify';
const app = Fastify();
app.get('/', async () => ({ ok: true, msg: 'Hello from Fastify TS' }));
app.listen({ port: Number(process.env.PORT) || 3000, host: '0.0.0.0' }).then(() => console.log('Fastify TS on 3000'));
"# },
            TemplateFile { path: ".gitignore", content: ".env\nnode_modules\n" },
        ]
    },
    Template { // Python + FastAPI (minimal)
        name: "Python + FastAPI", kind: "backend", id: "python-fastapi",
        files: &[
            TemplateFile { path: "requirements.txt", content: "fastapi\nuvicorn\n" },
            TemplateFile { path: "main.py", content: r#"from fastapi import FastAPI
app = FastAPI()
@app.get('/')
async def root():
    return { 'ok': True, 'msg': 'Hello from FastAPI' }
"# },
        ]
    },
    Template { // Rust + Actix-web
        name: "Rust + Actix-web", kind: "backend", id: "rust-actix",
        files: &[
            TemplateFile { path: "Cargo.toml", content: r#"[package]
name = \"backend\"
version = \"0.1.0\"
edition = \"2021\"

[dependencies]
actix-web = \"4\"
"# },
            TemplateFile { path: "src/main.rs", content: r#"use actix_web::{get, App, HttpServer, Responder};
#[get("/")]
async fn root() -> impl Responder { "Hello from Actix" }
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(root))
        .bind(("0.0.0.0", 3000))?
        .run()
        .await
}
"# },
        ]
    },
];