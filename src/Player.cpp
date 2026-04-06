#include "Player.hpp"
#include <math.h>

Player::Player() : 
    position({400, 225}),
    angle(0.0f),
    speed(3.0f), 
    is_moving(false)
{
    this->sprite_sheet = std::make_shared<Sheet>(Ani::PATH, Ani::WIDTH, Ani::HEIGHT);

    // Using the namespace fixes the 0-frame bug!
    this->animations[PlayerAni::IDLE] = std::make_unique<Animation>(
        sprite_sheet, 
        PlayerAnimConfig::IDLE_START_COL, PlayerAnimConfig::IDLE_END_COL, 
        PlayerAnimConfig::IDLE_START_ROW, PlayerAnimConfig::IDLE_END_ROW, 
        4.0f, 4.0f, PlayerAnimConfig::IDLE_FRAMES
    );    

    this->animations[PlayerAni::RUNRIGHT] = std::make_unique<Animation>(
        sprite_sheet, 
        PlayerAnimConfig::RUN_RIGHT_START_COL, PlayerAnimConfig::RUN_RIGHT_END_COL, 
        PlayerAnimConfig::RUN_RIGHT_START_ROW, PlayerAnimConfig::RUN_RIGHT_END_ROW, 
        4.0f, 4.0f, PlayerAnimConfig::RUN_RIGHT_FRAMES
    );    

    this->animations[PlayerAni::RUNLEFT] = std::make_unique<Animation>(
        sprite_sheet, 
        PlayerAnimConfig::RUN_LEFT_START_COL, PlayerAnimConfig::RUN_LEFT_END_COL, 
        PlayerAnimConfig::RUN_LEFT_START_ROW, PlayerAnimConfig::RUN_LEFT_END_ROW, 
        4.0f, 4.0f, PlayerAnimConfig::RUN_LEFT_FRAMES
    );    

    this->active_ani = PlayerAni::IDLE;
}

void Player::Update(float frame_speed) {
    Vector2 mouse_pos = GetMousePosition();
    this->calculate_angle(mouse_pos);

    if (IsMouseButtonDown(MOUSE_LEFT_BUTTON)) 
        this->target_pos = mouse_pos;
        
    this->move_logic();
    this->chose_curr_animation();
}

void Player::Draw() {
    this->animations[active_ani]->draw_frame(this->position);
}

void Player::calculate_angle(Vector2 mouse_position){
    float dx = mouse_position.x - this->position.x;
    float dy = mouse_position.y - this->position.y;
    
    float angle_rad = atan2(dx, dy);
    this->angle = angle_rad * RAD2DEG;

    if (this->angle < 0.0f) 
        this->angle += 360.0f;
}


void Player::move_logic(){
    this->position = this->target_pos;
}

PlayerAni Player::chose_curr_animation(){
    if(this->is_moving){
        if( this->angle <= 180){
            this->animations[PlayerAni::RUNRIGHT]->curr_frame++;
            this->animations[PlayerAni::RUNLEFT]->curr_frame = 0;
            return PlayerAni::RUNRIGHT;
        }
        else{
            this->animations[PlayerAni::RUNLEFT]->curr_frame++;
            this->animations[PlayerAni::RUNRIGHT]->curr_frame = 0; 
            return PlayerAni::RUNLEFT;
        }
    }

    auto& idel_ani = this->animations[PlayerAni::IDLE];
    float frame_num = ceil(this->angle / idel_ani->frame_amount);
    
    idel_ani->curr_frame = frame_num;
    return PlayerAni::IDLE;
    

}
