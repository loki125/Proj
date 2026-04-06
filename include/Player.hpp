#pragma once

#include <raylib.h>
#include <raymath.h> // Added for vector movement and distance
#include <memory>
#include <map>

#include "Textures.hpp" 


class Player {
public:
    Vector2 position;
    Vector2 target_pos;
    float angle;
    float speed;
    bool is_moving;

    std::shared_ptr<Sheet> sprite_sheet;
    std::map<PlayerAni, std::unique_ptr<Animation>> animations;
    PlayerAni active_ani;

    Player();
    void Update(float frame_speed);
    void Draw();

private:
    void calculate_angle(Vector2 mouse_position);
    void move_logic();
    
    PlayerAni chose_curr_animation();
};