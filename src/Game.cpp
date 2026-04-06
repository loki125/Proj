#include "Game.hpp"

Game::Game() : name("Atelier"), frame_speed(0.15f){
    InitWindow(800, 450, this->name.c_str());
    SetTargetFPS(60);

    this->player = std::make_unique<Player>();
    this->set_cam();
}

Game::~Game() {
    CloseWindow();
}

void Game::Update() {
    this->player->Update(this->frame_speed);
}

void Game::Draw() {
    BeginDrawing();
    ClearBackground(RAYWHITE);

    BeginMode2D(this->camera);

        this->player->Draw();

    EndMode2D(); // Turn the camera off

    EndDrawing();
}

void Game::set_cam(){
    // Set up the camera
    this->camera = { 0 };
    this->camera.target = { 400.0f, 225.0f }; // What to look at
    this->camera.offset = { 400.0f, 225.0f }; // Put the target in the middle of the 800x450 screen
    this->camera.rotation = 0.0f;
    this->camera.zoom = 1.0f; // ZOOM IN 3x!
}

void Game::Run() {
    while (!WindowShouldClose()) {
        Update();
        Draw();
    }
}