#pragma once

#include <raylib.h>
#include <string>
#include <memory>

#include "Inventory.hpp"
#include "Player.hpp"



class Game {
public:
    Game();
    ~Game();       // Destructor (runs when game closes)
    void Run();    // The Main Loop is inside here

private:
    void Update();
    void Draw();
    void set_cam();

    std::unique_ptr<Player> player;
    Camera2D camera;
    std::string name;
    float frame_speed;
};